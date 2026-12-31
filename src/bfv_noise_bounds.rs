//! Conservative coefficientwise absolute-bound arithmetic for doctoral Paper 1.
//!
//! Provides checked coefficientwise bounds for selected BFV encryption,
//! multiplication, phase-lift, and decoding-margin terms. It does not implement
//! sampling or encryption, establish caller-supplied bound provenance, or prove
//! a complete BFV scheme or its cryptographic security.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbsBound(u128);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundError {
    ZeroRingDimension,
    DimensionOverflow,
    ArithmeticOverflow,
    InvalidModulus,
}

impl AbsBound {
    pub const ZERO: Self = Self(0);

    pub const fn new(value: u128) -> Self {
        Self(value)
    }

    pub const fn value(self) -> u128 {
        self.0
    }

    /// Triangle-inequality bound for coefficientwise addition or subtraction.
    pub fn add(self, rhs: Self) -> Result<Self, BoundError> {
        self.0
            .checked_add(rhs.0)
            .map(Self)
            .ok_or(BoundError::ArithmeticOverflow)
    }

    /// Bound for one coefficient of a negacyclic product:
    /// ||f*g||_infinity <= N * ||f||_infinity * ||g||_infinity.
    pub fn negacyclic_product(self, rhs: Self, ring_dimension: usize) -> Result<Self, BoundError> {
        if ring_dimension == 0 {
            return Err(BoundError::ZeroRingDimension);
        }
        let n = u128::try_from(ring_dimension).map_err(|_| BoundError::DimensionOverflow)?;
        self.0
            .checked_mul(rhs.0)
            .and_then(|v| v.checked_mul(n))
            .map(Self)
            .ok_or(BoundError::ArithmeticOverflow)
    }
}

/// Derives the deterministic coefficientwise support bound for fresh
/// BFV encryption phase error:
///
/// E_enc <= N*E_e*E_u + E_e1 + N*E_e2*S.
///
/// The inputs are caller-supplied support bounds. This function does not
/// implement sampling or verify the provenance of those bounds.
pub fn bfv_encryption_phase_error_bound(
    ring_dimension: usize,
    key_error_bound: AbsBound,
    randomness_bound: AbsBound,
    encryption_error_1_bound: AbsBound,
    encryption_error_2_bound: AbsBound,
    secret_coefficient_bound: AbsBound,
) -> Result<AbsBound, BoundError> {
    let eu = key_error_bound.negacyclic_product(randomness_bound, ring_dimension)?;
    let e2s =
        encryption_error_2_bound.negacyclic_product(secret_coefficient_bound, ring_dimension)?;

    eu.add(encryption_error_1_bound)?.add(e2s)
}

/// Checks the strict initial BFV decryption condition:
/// t*E_enc + (Q mod t)*floor(t/2) < Q/2.
///
/// The doubled comparison avoids fractional arithmetic.
/// This checks the full centered plaintext interval.
pub fn bfv_initial_decryption_margin_holds(
    encryption_error_bound: AbsBound,
    plaintext_modulus: u128,
    ciphertext_modulus: u128,
) -> Result<bool, BoundError> {
    if plaintext_modulus < 2 || ciphertext_modulus < plaintext_modulus {
        return Err(BoundError::InvalidModulus);
    }

    let remainder = ciphertext_modulus % plaintext_modulus;
    let message_bound = plaintext_modulus / 2;

    let scaled_error = plaintext_modulus
        .checked_mul(encryption_error_bound.value())
        .ok_or(BoundError::ArithmeticOverflow)?;

    let remainder_term = remainder
        .checked_mul(message_bound)
        .ok_or(BoundError::ArithmeticOverflow)?;

    let doubled_lhs = scaled_error
        .checked_add(remainder_term)
        .and_then(|v| v.checked_mul(2))
        .ok_or(BoundError::ArithmeticOverflow)?;

    Ok(doubled_lhs < ciphertext_modulus)
}

/// Returns twice the conservative phase-error bound introduced by
/// componentwise rounding of a three-component tensor ciphertext:
///
/// 2 E_round <= 1 + N*S + N^2*S^2.
///
/// The doubled representation keeps the half-integer rounding bound exact.
pub fn twice_weighted_tensor_rounding_bound(
    ring_dimension: usize,
    secret_coefficient_bound: u128,
) -> Result<u128, BoundError> {
    if ring_dimension == 0 {
        return Err(BoundError::ZeroRingDimension);
    }
    let n = u128::try_from(ring_dimension).map_err(|_| BoundError::DimensionOverflow)?;
    let ns = n
        .checked_mul(secret_coefficient_bound)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let n2s2 = n
        .checked_mul(n)
        .and_then(|v| v.checked_mul(secret_coefficient_bound))
        .and_then(|v| v.checked_mul(secret_coefficient_bound))
        .ok_or(BoundError::ArithmeticOverflow)?;
    1u128
        .checked_add(ns)
        .and_then(|v| v.checked_add(n2s2))
        .ok_or(BoundError::ArithmeticOverflow)
}

/// Derives a conservative integer upper bound for the non-rounding
/// phase error of one BFV ciphertext-ciphertext multiplication.
///
/// The returned value is ceil(E_pre), where
///
/// E_pre <= (t^2*C + t*Delta*r*M12
///             + t*(2*r*Q-r^2)*K_int) / (Q*t),
/// C = N*Delta*(M1*E2 + M2*E1) + N*E1*E2,
/// K_int = floor((N*M1*M2 + M12)/t),
/// Delta = floor(Q/t), r = Q mod t.
/// The quotient contribution is reduced modulo Q before bounding:
/// t^2*Delta^2/Q = Q - 2*r + r^2/Q, so the Q*k term vanishes.
///
/// This combines the scaled phase cross-terms and the exact plaintext
/// product/floor-scale discrepancy bound. It assumes exact Q/P tensor
/// reconstruction, no approximate base-extension error, and the centered
/// plaintext quotient relation documented in
/// docs/doctoral_paper1_bfv_noise_recurrence.md.
///
/// # Caller preconditions
///
/// - `message_bound_1` and `message_bound_2` bound the coefficient
///   magnitudes of the exact input plaintext representatives used in the
///   phase relations. For the current `encrypt_reference` interface these
///   representatives are canonical in [0,t), so the full-domain bounds are
///   M1 = M2 = t - 1; do not substitute centered-input bounds.
/// - `phase_error_bound_1` and `phase_error_bound_2` bound the
///   corresponding pre-multiplication phase errors.
/// - `product_message_bound` bounds the centered representative of
///   the plaintext product modulo t (for the full centered output domain,
///   floor(t/2)).
/// - The canonical-input / centered-output convention and the coefficientwise
///   quotient bound for k satisfy the recurrence documented in
///   `docs/doctoral_paper1_bfv_noise_recurrence.md`.
///
/// This function does not validate these mathematical preconditions.
/// Its result is conservative only when all supplied bounds are valid.
pub fn bfv_multiplication_pre_rounding_error_bound(
    ring_dimension: usize,
    plaintext_modulus: u128,
    ciphertext_modulus: u128,
    message_bound_1: u128,
    message_bound_2: u128,
    phase_error_bound_1: u128,
    phase_error_bound_2: u128,
    product_message_bound: u128,
) -> Result<u128, BoundError> {
    if ring_dimension == 0 {
        return Err(BoundError::ZeroRingDimension);
    }
    if plaintext_modulus < 2 || ciphertext_modulus < plaintext_modulus {
        return Err(BoundError::InvalidModulus);
    }

    let n = u128::try_from(ring_dimension).map_err(|_| BoundError::DimensionOverflow)?;
    let delta = ciphertext_modulus / plaintext_modulus;
    let r = ciphertext_modulus % plaintext_modulus;

    let cross_messages = message_bound_1
        .checked_mul(phase_error_bound_2)
        .and_then(|v| {
            message_bound_2
                .checked_mul(phase_error_bound_1)
                .and_then(|w| v.checked_add(w))
        })
        .ok_or(BoundError::ArithmeticOverflow)?;
    let scaled_cross = delta
        .checked_mul(cross_messages)
        .and_then(|v| v.checked_mul(n))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let error_product = phase_error_bound_1
        .checked_mul(phase_error_bound_2)
        .and_then(|v| v.checked_mul(n))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let c = scaled_cross
        .checked_add(error_product)
        .ok_or(BoundError::ArithmeticOverflow)?;

    let k_num = n
        .checked_mul(message_bound_1)
        .and_then(|v| v.checked_mul(message_bound_2))
        .and_then(|v| v.checked_add(product_message_bound))
        .ok_or(BoundError::ArithmeticOverflow)?;

    // Common denominator Q*t. Reduce the plaintext quotient term modulo Q:
    // (t^2*Delta^2/Q - Q)*k = (-2*r + r^2/Q)*k.
    let scaled_cross_numerator = plaintext_modulus
        .checked_mul(plaintext_modulus)
        .and_then(|v| v.checked_mul(c))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let floor_scale_numerator = plaintext_modulus
        .checked_mul(delta)
        .and_then(|v| v.checked_mul(r))
        .and_then(|v| v.checked_mul(product_message_bound))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let quotient_factor = r
        .checked_mul(ciphertext_modulus)
        .and_then(|v| v.checked_mul(2))
        .and_then(|v| r.checked_mul(r).and_then(|r2| v.checked_sub(r2)))
        .ok_or(BoundError::ArithmeticOverflow)?;
    // Since k is integer and |k| <= K_num / t, use the
    // sharper integral bound floor(K_num / t).
    let quotient_bound = k_num / plaintext_modulus;
    // Multiply by the integral quotient bound first. In particular,
    // a zero quotient bound must produce zero without an avoidable
    // intermediate overflow.
    let quotient_numerator = quotient_factor
        .checked_mul(quotient_bound)
        .and_then(|v| v.checked_mul(plaintext_modulus))
        .ok_or(BoundError::ArithmeticOverflow)?;

    let numerator = scaled_cross_numerator
        .checked_add(floor_scale_numerator)
        .and_then(|v| v.checked_add(quotient_numerator))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let denominator = ciphertext_modulus
        .checked_mul(plaintext_modulus)
        .ok_or(BoundError::ArithmeticOverflow)?;

    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    if remainder == 0 {
        Ok(quotient)
    } else {
        quotient
            .checked_add(1)
            .ok_or(BoundError::ArithmeticOverflow)
    }
}

/// Derives a conservative coefficientwise bound for the additional phase
/// contribution caused by nonzero integer lift quotients in the input phases.
///
/// For each input i, if
/// x_i = c0_i + c1_i*s = Delta*m_i + e_i + Q*z_i,
/// then
/// ||z_i||_infinity <= floor((B0_i + N*B1_i*S + Delta*M_i + E_i)/Q).
///
/// The returned bound is
/// E_lift <= t*N*(Z1*(Delta*M2+E2)
///                    + Z2*(Delta*M1+E1)
///                    + Q*Z1*Z2).
///
/// B0_i and B1_i bound centered coefficients of the two ciphertext components;
/// M_i and E_i bound the corresponding message and input phase error;
/// S bounds centered secret coefficients. All inputs are nonnegative integers.
/// This is a bound on the lift term only, not a complete BFV correctness proof.
pub fn bfv_phase_lift_error_bound(
    ring_dimension: usize,
    plaintext_modulus: u128,
    ciphertext_modulus: u128,
    secret_coefficient_bound: u128,
    component0_bound_1: u128,
    component1_bound_1: u128,
    message_bound_1: u128,
    phase_error_bound_1: u128,
    component0_bound_2: u128,
    component1_bound_2: u128,
    message_bound_2: u128,
    phase_error_bound_2: u128,
) -> Result<u128, BoundError> {
    if ring_dimension == 0 {
        return Err(BoundError::ZeroRingDimension);
    }
    if plaintext_modulus < 2 || ciphertext_modulus < plaintext_modulus {
        return Err(BoundError::InvalidModulus);
    }

    let n = u128::try_from(ring_dimension).map_err(|_| BoundError::DimensionOverflow)?;
    let delta = ciphertext_modulus / plaintext_modulus;

    let lift_numerator_1 = component1_bound_1
        .checked_mul(n)
        .and_then(|v| v.checked_mul(secret_coefficient_bound))
        .and_then(|v| v.checked_add(component0_bound_1))
        .and_then(|v| {
            delta
                .checked_mul(message_bound_1)
                .and_then(|m| v.checked_add(m))
        })
        .and_then(|v| v.checked_add(phase_error_bound_1))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let lift_numerator_2 = component1_bound_2
        .checked_mul(n)
        .and_then(|v| v.checked_mul(secret_coefficient_bound))
        .and_then(|v| v.checked_add(component0_bound_2))
        .and_then(|v| {
            delta
                .checked_mul(message_bound_2)
                .and_then(|m| v.checked_add(m))
        })
        .and_then(|v| v.checked_add(phase_error_bound_2))
        .ok_or(BoundError::ArithmeticOverflow)?;

    let z1 = lift_numerator_1 / ciphertext_modulus;
    let z2 = lift_numerator_2 / ciphertext_modulus;

    let scaled_message_error_1 = delta
        .checked_mul(message_bound_1)
        .and_then(|v| v.checked_add(phase_error_bound_1))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let scaled_message_error_2 = delta
        .checked_mul(message_bound_2)
        .and_then(|v| v.checked_add(phase_error_bound_2))
        .ok_or(BoundError::ArithmeticOverflow)?;

    let term_1 = z1
        .checked_mul(scaled_message_error_2)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let term_2 = z2
        .checked_mul(scaled_message_error_1)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let term_3 = ciphertext_modulus
        .checked_mul(z1)
        .and_then(|v| v.checked_mul(z2))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let sum = term_1
        .checked_add(term_2)
        .and_then(|v| v.checked_add(term_3))
        .ok_or(BoundError::ArithmeticOverflow)?;

    plaintext_modulus
        .checked_mul(n)
        .and_then(|v| v.checked_mul(sum))
        .ok_or(BoundError::ArithmeticOverflow)
}

/// Derives the additional phase error caused by nonzero integer lift
/// quotients when multiplying two three-component ciphertexts.
///
/// For each input i:
/// x_i = c0_i + c1_i*s + c2_i*s^2
///     = Delta*m_i + e_i + Q*z_i.
///
/// The lift quotient satisfies
/// Z_i <= floor((B0_i + N*B1_i*S + N^2*B2_i*S^2
///                    + Delta*M_i + E_i) / Q).
///
/// The returned bound is
/// E_lift <= t*N*(Z1*(Delta*M2+E2)
///                    + Z2*(Delta*M1+E1)
///                    + Q*Z1*Z2).
///
/// B0_i, B1_i, and B2_i bound the centered coefficients of the three
/// ciphertext components. M_i and E_i bound the centered message and
/// complete input phase error. S bounds centered secret coefficients.
/// This bounds the lift contribution only; it is not a complete correctness
/// proof and does not implement three-component ciphertext multiplication.
pub fn bfv_phase_lift_error_bound_for_three_component_ciphertexts(
    ring_dimension: usize,
    plaintext_modulus: u128,
    ciphertext_modulus: u128,
    secret_coefficient_bound: u128,
    component0_bound_1: u128,
    component1_bound_1: u128,
    component2_bound_1: u128,
    message_bound_1: u128,
    phase_error_bound_1: u128,
    component0_bound_2: u128,
    component1_bound_2: u128,
    component2_bound_2: u128,
    message_bound_2: u128,
    phase_error_bound_2: u128,
) -> Result<u128, BoundError> {
    if ring_dimension == 0 {
        return Err(BoundError::ZeroRingDimension);
    }
    if plaintext_modulus < 2 || ciphertext_modulus < plaintext_modulus {
        return Err(BoundError::InvalidModulus);
    }

    let n = u128::try_from(ring_dimension).map_err(|_| BoundError::DimensionOverflow)?;
    let delta = ciphertext_modulus / plaintext_modulus;

    // Compute each nonnegative product in an order that avoids unnecessary
    // intermediate overflow when a supplied factor is zero.
    let lift_numerator = |b0: u128,
                          b1: u128,
                          b2: u128,
                          message_bound: u128,
                          phase_error_bound: u128|
     -> Result<u128, BoundError> {
        let component1_term = b1
            .checked_mul(secret_coefficient_bound)
            .and_then(|v| v.checked_mul(n))
            .ok_or(BoundError::ArithmeticOverflow)?;

        let component2_term = b2
            .checked_mul(secret_coefficient_bound)
            .and_then(|v| v.checked_mul(secret_coefficient_bound))
            .and_then(|v| v.checked_mul(n))
            .and_then(|v| v.checked_mul(n))
            .ok_or(BoundError::ArithmeticOverflow)?;

        let scaled_message = delta
            .checked_mul(message_bound)
            .ok_or(BoundError::ArithmeticOverflow)?;

        b0.checked_add(component1_term)
            .and_then(|v| v.checked_add(component2_term))
            .and_then(|v| v.checked_add(scaled_message))
            .and_then(|v| v.checked_add(phase_error_bound))
            .ok_or(BoundError::ArithmeticOverflow)
    };

    let numerator_1 = lift_numerator(
        component0_bound_1,
        component1_bound_1,
        component2_bound_1,
        message_bound_1,
        phase_error_bound_1,
    )?;
    let numerator_2 = lift_numerator(
        component0_bound_2,
        component1_bound_2,
        component2_bound_2,
        message_bound_2,
        phase_error_bound_2,
    )?;

    let z1 = numerator_1 / ciphertext_modulus;
    let z2 = numerator_2 / ciphertext_modulus;

    let scaled_message_error_1 = delta
        .checked_mul(message_bound_1)
        .and_then(|v| v.checked_add(phase_error_bound_1))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let scaled_message_error_2 = delta
        .checked_mul(message_bound_2)
        .and_then(|v| v.checked_add(phase_error_bound_2))
        .ok_or(BoundError::ArithmeticOverflow)?;

    let term_1 = z1
        .checked_mul(scaled_message_error_2)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let term_2 = z2
        .checked_mul(scaled_message_error_1)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let term_3 = ciphertext_modulus
        .checked_mul(z1)
        .and_then(|v| v.checked_mul(z2))
        .ok_or(BoundError::ArithmeticOverflow)?;

    let sum = term_1
        .checked_add(term_2)
        .and_then(|v| v.checked_add(term_3))
        .ok_or(BoundError::ArithmeticOverflow)?;

    plaintext_modulus
        .checked_mul(n)
        .and_then(|v| v.checked_mul(sum))
        .ok_or(BoundError::ArithmeticOverflow)
}

/// Derives the phase-lift contribution for ciphertexts with five components.
///
/// For each input i, the phase polynomial is bounded by
/// B0_i + N*B1_i*S + N^2*B2_i*S^2
///     + N^3*B3_i*S^3 + N^4*B4_i*S^4.
///
/// With Delta=floor(Q/t), define
/// Zi=floor((phase_bound_i + Delta*Mi + Ei)/Q).
///
/// The returned bound is
/// E_lift <= t*N*(Z1*(Delta*M2+E2)
///                    + Z2*(Delta*M1+E1)
///                    + Q*Z1*Z2).
///
/// Each array contains coefficient bounds for components 0 through 4.
/// This bounds the lift contribution only. It does not implement
/// five-component ciphertext multiplication or relinearization.
pub fn bfv_phase_lift_error_bound_for_five_component_ciphertexts(
    ring_dimension: usize,
    plaintext_modulus: u128,
    ciphertext_modulus: u128,
    secret_coefficient_bound: u128,
    component_bounds_1: [u128; 5],
    message_bound_1: u128,
    phase_error_bound_1: u128,
    component_bounds_2: [u128; 5],
    message_bound_2: u128,
    phase_error_bound_2: u128,
) -> Result<u128, BoundError> {
    if ring_dimension == 0 {
        return Err(BoundError::ZeroRingDimension);
    }
    if plaintext_modulus < 2 || ciphertext_modulus < plaintext_modulus {
        return Err(BoundError::InvalidModulus);
    }

    let n = u128::try_from(ring_dimension).map_err(|_| BoundError::DimensionOverflow)?;
    let delta = ciphertext_modulus / plaintext_modulus;

    let lift_numerator = |bounds: [u128; 5],
                          message_bound: u128,
                          phase_error_bound: u128|
     -> Result<u128, BoundError> {
        let mut phase_bound = bounds[0];

        for (degree, component_bound) in bounds.iter().enumerate().skip(1) {
            // A zero component contributes zero without requiring its
            // potentially large weighting factor to be representable.
            if *component_bound == 0 {
                continue;
            }

            let mut term = *component_bound;
            for _ in 0..degree {
                term = term
                    .checked_mul(secret_coefficient_bound)
                    .and_then(|v| v.checked_mul(n))
                    .ok_or(BoundError::ArithmeticOverflow)?;
            }

            phase_bound = phase_bound
                .checked_add(term)
                .ok_or(BoundError::ArithmeticOverflow)?;
        }

        let scaled_message = delta
            .checked_mul(message_bound)
            .ok_or(BoundError::ArithmeticOverflow)?;

        phase_bound
            .checked_add(scaled_message)
            .and_then(|v| v.checked_add(phase_error_bound))
            .ok_or(BoundError::ArithmeticOverflow)
    };

    let numerator_1 = lift_numerator(component_bounds_1, message_bound_1, phase_error_bound_1)?;
    let numerator_2 = lift_numerator(component_bounds_2, message_bound_2, phase_error_bound_2)?;

    let z1 = numerator_1 / ciphertext_modulus;
    let z2 = numerator_2 / ciphertext_modulus;

    let scaled_message_error_1 = delta
        .checked_mul(message_bound_1)
        .and_then(|v| v.checked_add(phase_error_bound_1))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let scaled_message_error_2 = delta
        .checked_mul(message_bound_2)
        .and_then(|v| v.checked_add(phase_error_bound_2))
        .ok_or(BoundError::ArithmeticOverflow)?;

    let term_1 = z1
        .checked_mul(scaled_message_error_2)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let term_2 = z2
        .checked_mul(scaled_message_error_1)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let term_3 = ciphertext_modulus
        .checked_mul(z1)
        .and_then(|v| v.checked_mul(z2))
        .ok_or(BoundError::ArithmeticOverflow)?;

    let sum = term_1
        .checked_add(term_2)
        .and_then(|v| v.checked_add(term_3))
        .ok_or(BoundError::ArithmeticOverflow)?;

    plaintext_modulus
        .checked_mul(n)
        .and_then(|v| v.checked_mul(sum))
        .ok_or(BoundError::ArithmeticOverflow)
}

/// Derives the phase-lift bound using only the universal centered-residue
/// bound for ciphertext components: |c_{j,k}| <= floor(Q/2).
///
/// This fallback does not require a particular encryption distribution. It is
/// valid when every component coefficient is first represented by its centered
/// representative modulo Q. It is usually looser than bounds derived from a
/// concrete encryption and sampling specification.
pub fn bfv_phase_lift_error_bound_for_centered_components(
    ring_dimension: usize,
    plaintext_modulus: u128,
    ciphertext_modulus: u128,
    secret_coefficient_bound: u128,
    message_bound_1: u128,
    phase_error_bound_1: u128,
    message_bound_2: u128,
    phase_error_bound_2: u128,
) -> Result<u128, BoundError> {
    let component_bound = ciphertext_modulus / 2;
    bfv_phase_lift_error_bound(
        ring_dimension,
        plaintext_modulus,
        ciphertext_modulus,
        secret_coefficient_bound,
        component_bound,
        component_bound,
        message_bound_1,
        phase_error_bound_1,
        component_bound,
        component_bound,
        message_bound_2,
        phase_error_bound_2,
    )
}

/// Checks the strict BFV decoding margin without floating-point arithmetic.
///
/// Inputs are integer upper bounds with the convention:
/// t * (E_pre + E_round) + M*r < Q/2,
/// where 2*E_round <= 1 + N*S + N^2*S^2.
/// The equivalent doubled inequality is checked exactly:
/// t*(2*E_pre + 2*E_round_bound) + 2*M*r < Q.
///
/// E_pre must already conservatively include every non-rounding phase-error
/// contribution, including the plaintext-product lift discrepancy.
pub fn strict_tensor_decoding_margin_holds(
    ring_dimension: usize,
    secret_coefficient_bound: u128,
    pre_rounding_error_bound: u128,
    plaintext_coefficient_bound: u128,
    plaintext_modulus: u128,
    ciphertext_modulus: u128,
    scale_remainder: u128,
) -> Result<bool, BoundError> {
    if ring_dimension == 0 {
        return Err(BoundError::ZeroRingDimension);
    }
    if plaintext_modulus < 2
        || ciphertext_modulus < plaintext_modulus
        || scale_remainder >= plaintext_modulus
        || scale_remainder != ciphertext_modulus % plaintext_modulus
    {
        return Err(BoundError::InvalidModulus);
    }

    let twice_rounding =
        twice_weighted_tensor_rounding_bound(ring_dimension, secret_coefficient_bound)?;
    let twice_pre_error = pre_rounding_error_bound
        .checked_mul(2)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let twice_total_error = twice_pre_error
        .checked_add(twice_rounding)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let scaled_error = plaintext_modulus
        .checked_mul(twice_total_error)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let message_remainder = plaintext_coefficient_bound
        .checked_mul(scale_remainder)
        .and_then(|v| v.checked_mul(2))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let lhs = scaled_error
        .checked_add(message_remainder)
        .ok_or(BoundError::ArithmeticOverflow)?;

    Ok(lhs < ciphertext_modulus)
}

/// Computes the multiplication decoding margin using the universal
/// centered-component phase-lift bound.
///
/// This helper includes the pre-rounding error, phase-lift error, and
/// componentwise tensor-rounding contribution. A true result is sufficient
/// only under the assumptions documented on
/// `bfv_multiplication_margin_with_centered_components`; it is not a
/// standalone BFV correctness or security proof.
pub fn bfv_multiplication_decoding_margin_holds(
    ring_dimension: usize,
    secret_coefficient_bound: u128,
    plaintext_modulus: u128,
    ciphertext_modulus: u128,
    message_bound_1: u128,
    message_bound_2: u128,
    phase_error_bound_1: u128,
    phase_error_bound_2: u128,
    product_message_bound: u128,
) -> Result<bool, BoundError> {
    bfv_multiplication_margin_with_centered_components(
        ring_dimension,
        secret_coefficient_bound,
        plaintext_modulus,
        ciphertext_modulus,
        message_bound_1,
        message_bound_2,
        phase_error_bound_1,
        phase_error_bound_2,
        product_message_bound,
    )
    .map(|report| report.holds)
}

/// Auditable result of a multiplication decoding-margin evaluation using
/// universal centered ciphertext-component bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CenteredComponentMarginReport {
    pub pre_rounding_error_bound: u128,
    pub phase_lift_error_bound: u128,
    pub combined_pre_rounding_error_bound: u128,
    /// Left-hand side of the strict doubled inequality.
    pub doubled_margin_lhs: u128,
    /// Right-hand side of the strict doubled inequality (Q).
    pub doubled_margin_rhs: u128,
    pub holds: bool,
}

/// Evaluates the multiplication decoding margin after including the phase-lift
/// term derived from the universal centered-residue component bound.
///
/// This is intentionally conservative and distribution-independent. It
/// assumes exact Q/P reconstruction, exact componentwise scale-and-round,
/// centered component representatives modulo Q, and the symbolic message and
/// phase-error bounds supplied by the caller. A positive result is sufficient
/// only under those assumptions; it is not a scheme or security proof.
///
/// # Caller preconditions
///
/// - `secret_coefficient_bound` bounds the coefficients of the centered
///   integer representative of the secret.
/// - The message and phase-error bounds are valid for the two input
///   ciphertexts and their supported plaintext domain.
/// - The product-message bound is valid for the centered plaintext
///   representative of the product modulo t, under the documented
///   quotient convention.
///
/// This helper uses universal centered-residue bounds for the ciphertext
/// components; it does not derive or validate the caller-supplied message,
/// phase-error, or secret bounds.
pub fn bfv_multiplication_margin_with_centered_components(
    ring_dimension: usize,
    secret_coefficient_bound: u128,
    plaintext_modulus: u128,
    ciphertext_modulus: u128,
    message_bound_1: u128,
    message_bound_2: u128,
    phase_error_bound_1: u128,
    phase_error_bound_2: u128,
    product_message_bound: u128,
) -> Result<CenteredComponentMarginReport, BoundError> {
    let pre_rounding = bfv_multiplication_pre_rounding_error_bound(
        ring_dimension,
        plaintext_modulus,
        ciphertext_modulus,
        message_bound_1,
        message_bound_2,
        phase_error_bound_1,
        phase_error_bound_2,
        product_message_bound,
    )?;
    let phase_lift = bfv_phase_lift_error_bound_for_centered_components(
        ring_dimension,
        plaintext_modulus,
        ciphertext_modulus,
        secret_coefficient_bound,
        message_bound_1,
        phase_error_bound_1,
        message_bound_2,
        phase_error_bound_2,
    )?;
    let combined = pre_rounding
        .checked_add(phase_lift)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let twice_rounding =
        twice_weighted_tensor_rounding_bound(ring_dimension, secret_coefficient_bound)?;
    let twice_pre = combined
        .checked_mul(2)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let scaled_error = plaintext_modulus
        .checked_mul(
            twice_pre
                .checked_add(twice_rounding)
                .ok_or(BoundError::ArithmeticOverflow)?,
        )
        .ok_or(BoundError::ArithmeticOverflow)?;
    let remainder = ciphertext_modulus % plaintext_modulus;
    let message_remainder = product_message_bound
        .checked_mul(remainder)
        .and_then(|v| v.checked_mul(2))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let lhs = scaled_error
        .checked_add(message_remainder)
        .ok_or(BoundError::ArithmeticOverflow)?;
    Ok(CenteredComponentMarginReport {
        pre_rounding_error_bound: pre_rounding,
        phase_lift_error_bound: phase_lift,
        combined_pre_rounding_error_bound: combined,
        doubled_margin_lhs: lhs,
        doubled_margin_rhs: ciphertext_modulus,
        holds: lhs < ciphertext_modulus,
    })
}

/// Auditable result for the direct centered-modular BFV multiplication path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModularMultiplicationMarginReport {
    /// Ceiling bound for E_cross + E_delta_scale.
    pub base_pre_rounding_error_bound: u128,
    /// Bound G for the modular quotient in the direct modular recurrence.
    pub modular_quotient_bound: u128,
    /// The corresponding phase contribution t*G.
    pub modular_quotient_error_bound: u128,
    /// Sum of the base and modular-quotient contributions.
    pub combined_pre_rounding_error_bound: u128,
    /// Twice the coefficientwise component-rounding bound.
    pub twice_rounding_error_bound: u128,
    /// Left-hand side of the strict doubled decoding inequality.
    pub doubled_margin_lhs: u128,
    /// Right-hand side of the strict doubled decoding inequality (Q).
    pub doubled_margin_rhs: u128,
    pub holds: bool,
}

/// Bounds the direct centered-modular quotient G:
///
/// G = floor((floor(Q/2)*(1 + N*S + N^2*S^2)
///            + N*(Delta*M1 + E1)*(Delta*M2 + E2)) / Q),
/// where Delta=floor(Q/t).
///
/// The inputs are caller-supplied coefficientwise bounds. This helper
/// evaluates the documented symbolic bound; it does not establish the
/// provenance of those bounds or implement ciphertext multiplication.
pub fn bfv_modular_tensor_quotient_bound(
    ring_dimension: usize,
    plaintext_modulus: u128,
    ciphertext_modulus: u128,
    secret_coefficient_bound: u128,
    message_bound_1: u128,
    phase_error_bound_1: u128,
    message_bound_2: u128,
    phase_error_bound_2: u128,
) -> Result<u128, BoundError> {
    if ring_dimension == 0 {
        return Err(BoundError::ZeroRingDimension);
    }
    if plaintext_modulus < 2 || ciphertext_modulus < plaintext_modulus {
        return Err(BoundError::InvalidModulus);
    }

    let n = u128::try_from(ring_dimension).map_err(|_| BoundError::DimensionOverflow)?;
    let delta = ciphertext_modulus / plaintext_modulus;
    let ns = n
        .checked_mul(secret_coefficient_bound)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let n2s2 = n
        .checked_mul(n)
        .and_then(|v| v.checked_mul(secret_coefficient_bound))
        .and_then(|v| v.checked_mul(secret_coefficient_bound))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let phase_weight = 1u128
        .checked_add(ns)
        .and_then(|v| v.checked_add(n2s2))
        .ok_or(BoundError::ArithmeticOverflow)?;

    let phase_bound = (ciphertext_modulus / 2)
        .checked_mul(phase_weight)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let input_phase_bound_1 = delta
        .checked_mul(message_bound_1)
        .and_then(|v| v.checked_add(phase_error_bound_1))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let input_phase_bound_2 = delta
        .checked_mul(message_bound_2)
        .and_then(|v| v.checked_add(phase_error_bound_2))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let product_bound = n
        .checked_mul(input_phase_bound_1)
        .and_then(|v| v.checked_mul(input_phase_bound_2))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let numerator = phase_bound
        .checked_add(product_bound)
        .ok_or(BoundError::ArithmeticOverflow)?;

    Ok(numerator / ciphertext_modulus)
}

/// Evaluates the strict decoding margin for the direct centered-modular
/// multiplication recurrence:
///
/// E_pre,mod <= E_cross + E_delta_scale + t*G,
/// E_final,mod <= E_pre,mod + (1 + N*S + N^2*S^2)/2.
///
/// The returned report keeps G separate from the QP phase-lift term. The
/// doubled comparison is exact and rejects equality. Caller-supplied message,
/// phase-error, and secret bounds must be valid for the supported domain.
pub fn bfv_modular_multiplication_margin(
    ring_dimension: usize,
    secret_coefficient_bound: u128,
    plaintext_modulus: u128,
    ciphertext_modulus: u128,
    message_bound_1: u128,
    message_bound_2: u128,
    phase_error_bound_1: u128,
    phase_error_bound_2: u128,
    product_message_bound: u128,
) -> Result<ModularMultiplicationMarginReport, BoundError> {
    let base = bfv_multiplication_pre_rounding_error_bound(
        ring_dimension,
        plaintext_modulus,
        ciphertext_modulus,
        message_bound_1,
        message_bound_2,
        phase_error_bound_1,
        phase_error_bound_2,
        product_message_bound,
    )?;
    let quotient = bfv_modular_tensor_quotient_bound(
        ring_dimension,
        plaintext_modulus,
        ciphertext_modulus,
        secret_coefficient_bound,
        message_bound_1,
        phase_error_bound_1,
        message_bound_2,
        phase_error_bound_2,
    )?;
    let quotient_error = plaintext_modulus
        .checked_mul(quotient)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let combined = base
        .checked_add(quotient_error)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let twice_rounding =
        twice_weighted_tensor_rounding_bound(ring_dimension, secret_coefficient_bound)?;
    let twice_pre = combined
        .checked_mul(2)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let scaled_error = plaintext_modulus
        .checked_mul(
            twice_pre
                .checked_add(twice_rounding)
                .ok_or(BoundError::ArithmeticOverflow)?,
        )
        .ok_or(BoundError::ArithmeticOverflow)?;
    let remainder = ciphertext_modulus % plaintext_modulus;
    let message_remainder = product_message_bound
        .checked_mul(remainder)
        .and_then(|v| v.checked_mul(2))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let lhs = scaled_error
        .checked_add(message_remainder)
        .ok_or(BoundError::ArithmeticOverflow)?;

    Ok(ModularMultiplicationMarginReport {
        base_pre_rounding_error_bound: base,
        modular_quotient_bound: quotient,
        modular_quotient_error_bound: quotient_error,
        combined_pre_rounding_error_bound: combined,
        twice_rounding_error_bound: twice_rounding,
        doubled_margin_lhs: lhs,
        doubled_margin_rhs: ciphertext_modulus,
        holds: lhs < ciphertext_modulus,
    })
}

/// Conservative coefficientwise bounds for the three raw tensor components
/// of two two-component ciphertexts. This bounds polynomial products before
/// BFV scale-and-round; it is not yet a decryption-noise recurrence.
pub fn tensor_component_bounds(
    a0: AbsBound,
    a1: AbsBound,
    b0: AbsBound,
    b1: AbsBound,
    ring_dimension: usize,
) -> Result<[AbsBound; 3], BoundError> {
    let d0 = a0.negacyclic_product(b0, ring_dimension)?;
    let cross_left = a0.negacyclic_product(b1, ring_dimension)?;
    let cross_right = a1.negacyclic_product(b0, ring_dimension)?;
    let d1 = cross_left.add(cross_right)?;
    let d2 = a1.negacyclic_product(b1, ring_dimension)?;
    Ok([d0, d1, d2])
}

/// Conservative coefficientwise bounds for the five raw tensor components
/// produced by multiplying two three-component ciphertexts.
///
/// For component k, the polynomial is the convolution sum
/// d_k = sum_{i+j=k} a_i*b_j, with i,j in 0..3.
/// Each negacyclic polynomial product contributes a factor N to its
/// coefficientwise absolute bound.
///
/// This bounds raw integer tensor coefficients before BFV scale-and-round.
/// It does not perform the multiplication or establish input-bound provenance.
pub fn tensor_component_bounds_for_three_component_ciphertexts(
    a: [AbsBound; 3],
    b: [AbsBound; 3],
    ring_dimension: usize,
) -> Result<[AbsBound; 5], BoundError> {
    let mut output = [AbsBound::ZERO; 5];

    for i in 0..3 {
        for j in 0..3 {
            let product = a[i].negacyclic_product(b[j], ring_dimension)?;
            output[i + j] = output[i + j].add(product)?;
        }
    }

    Ok(output)
}

/// Derives centered coefficient bounds for five tensor components after
/// exact BFV scale-and-round and reduction modulo Q.
///
/// Each input bounds the corresponding unreduced integer tensor coefficients.
/// The output bounds apply to centered representatives modulo Q.
/// This is a coefficient-bound calculation only; it does not perform
/// multiplication, scale-and-round, or establish input-bound provenance.
pub fn bfv_scaled_centered_five_component_bounds(
    raw_component_bounds: [AbsBound; 5],
    plaintext_modulus: u128,
    ciphertext_modulus: u128,
) -> Result<[AbsBound; 5], BoundError> {
    if plaintext_modulus < 2 || ciphertext_modulus < plaintext_modulus {
        return Err(BoundError::InvalidModulus);
    }

    let centered_limit = ciphertext_modulus / 2;
    let mut output = [AbsBound::ZERO; 5];

    for (index, raw_bound) in raw_component_bounds.iter().enumerate() {
        let scaled = raw_bound
            .value()
            .checked_mul(plaintext_modulus)
            .ok_or(BoundError::ArithmeticOverflow)?;

        let quotient = scaled / ciphertext_modulus;
        let remainder = scaled % ciphertext_modulus;

        // floor(x + 1/2), with ties toward positive infinity.
        let rounded_bound = if remainder > (ciphertext_modulus - 1) / 2 {
            quotient
                .checked_add(1)
                .ok_or(BoundError::ArithmeticOverflow)?
        } else {
            quotient
        };

        output[index] = AbsBound::new(rounded_bound.min(centered_limit));
    }

    Ok(output)
}

/// Derives centered coefficient bounds for the three tensor components
/// after exact BFV scale-and-round and reduction modulo Q.
///
/// Each input bound must bound the corresponding unreduced integer tensor
/// coefficients before scaling. The output bounds apply to the centered
/// representatives modulo Q.
///
/// This is a coefficient-magnitude bound only. It does not establish the
/// validity or provenance of the supplied input bounds, nor does it perform
/// the tensor multiplication or scale-and-round operation.
pub fn bfv_scaled_centered_tensor_component_bounds(
    raw_component_bounds: [AbsBound; 3],
    plaintext_modulus: u128,
    ciphertext_modulus: u128,
) -> Result<[AbsBound; 3], BoundError> {
    if plaintext_modulus < 2 || ciphertext_modulus < plaintext_modulus {
        return Err(BoundError::InvalidModulus);
    }

    let centered_limit = ciphertext_modulus / 2;

    let mut output = [AbsBound::ZERO; 3];
    for (index, raw_bound) in raw_component_bounds.iter().enumerate() {
        let scaled = raw_bound
            .value()
            .checked_mul(plaintext_modulus)
            .ok_or(BoundError::ArithmeticOverflow)?;

        let quotient = scaled / ciphertext_modulus;
        let remainder = scaled % ciphertext_modulus;

        // floor(x + 1/2), computed without doubling the remainder.
        // This is a conservative bound for either sign under ties toward +infinity.
        let rounded_bound = if remainder > (ciphertext_modulus - 1) / 2 {
            quotient
                .checked_add(1)
                .ok_or(BoundError::ArithmeticOverflow)?
        } else {
            quotient
        };

        output[index] = AbsBound::new(rounded_bound.min(centered_limit));
    }

    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::{tensor_component_bounds, AbsBound, BoundError};

    use super::bfv_scaled_centered_tensor_component_bounds;

    #[test]
    fn scaled_centered_bounds_handle_even_modulus_and_rounding_ties() {
        // t*D/Q = 1/2 for the first component; positive ties round upward.
        assert_eq!(
            bfv_scaled_centered_tensor_component_bounds(
                [AbsBound::new(1), AbsBound::new(2), AbsBound::new(100)],
                5,
                10,
            ),
            Ok([AbsBound::new(1), AbsBound::new(1), AbsBound::new(5)])
        );
    }

    #[test]
    fn scaled_centered_bounds_handle_odd_modulus() {
        assert_eq!(
            bfv_scaled_centered_tensor_component_bounds(
                [AbsBound::new(2), AbsBound::new(3), AbsBound::new(100)],
                2,
                9,
            ),
            Ok([AbsBound::new(0), AbsBound::new(1), AbsBound::new(4)])
        );
    }

    #[test]
    fn scaled_centered_bounds_handle_zero_inputs() {
        assert_eq!(
            bfv_scaled_centered_tensor_component_bounds([AbsBound::ZERO; 3], 3, 35,),
            Ok([AbsBound::ZERO; 3])
        );
    }

    #[test]
    fn scaled_centered_bounds_reject_invalid_moduli() {
        assert_eq!(
            bfv_scaled_centered_tensor_component_bounds([AbsBound::ZERO; 3], 1, 35),
            Err(BoundError::InvalidModulus)
        );
        assert_eq!(
            bfv_scaled_centered_tensor_component_bounds([AbsBound::ZERO; 3], 35, 3),
            Err(BoundError::InvalidModulus)
        );
    }

    #[test]
    fn scaled_centered_bounds_detect_multiplication_overflow() {
        assert_eq!(
            bfv_scaled_centered_tensor_component_bounds(
                [AbsBound::new(u128::MAX), AbsBound::ZERO, AbsBound::ZERO],
                3,
                35,
            ),
            Err(BoundError::ArithmeticOverflow)
        );
    }

    #[test]
    fn three_component_tensor_product_returns_five_convolution_bounds() {
        let result = super::tensor_component_bounds_for_three_component_ciphertexts(
            [AbsBound::new(1), AbsBound::new(2), AbsBound::new(3)],
            [AbsBound::new(4), AbsBound::new(5), AbsBound::new(6)],
            2,
        )
        .unwrap();

        assert_eq!(
            result,
            [
                AbsBound::new(8),
                AbsBound::new(26),
                AbsBound::new(56),
                AbsBound::new(54),
                AbsBound::new(36),
            ]
        );
    }

    #[test]
    fn three_component_tensor_product_detects_overflow() {
        assert_eq!(
            super::tensor_component_bounds_for_three_component_ciphertexts(
                [AbsBound::new(u128::MAX), AbsBound::ZERO, AbsBound::ZERO],
                [AbsBound::new(2), AbsBound::ZERO, AbsBound::ZERO],
                1,
            ),
            Err(BoundError::ArithmeticOverflow)
        );
    }

    #[test]
    fn five_component_scaled_bounds_round_and_clamp() {
        assert_eq!(
            super::bfv_scaled_centered_five_component_bounds(
                [
                    AbsBound::new(1),
                    AbsBound::new(6),
                    AbsBound::new(12),
                    AbsBound::new(18),
                    AbsBound::new(100),
                ],
                3,
                35,
            ),
            Ok([
                AbsBound::new(0),
                AbsBound::new(1),
                AbsBound::new(1),
                AbsBound::new(2),
                AbsBound::new(9),
            ])
        );
    }

    #[test]
    fn five_component_scaled_bounds_preserve_positive_tie_rounding() {
        assert_eq!(
            super::bfv_scaled_centered_five_component_bounds([AbsBound::new(1); 5], 5, 10,),
            Ok([AbsBound::new(1); 5])
        );
    }

    #[test]
    fn five_component_scaled_bounds_reject_invalid_moduli_and_overflow() {
        assert_eq!(
            super::bfv_scaled_centered_five_component_bounds([AbsBound::ZERO; 5], 1, 35,),
            Err(BoundError::InvalidModulus)
        );
        assert_eq!(
            super::bfv_scaled_centered_five_component_bounds(
                [
                    AbsBound::new(u128::MAX),
                    AbsBound::ZERO,
                    AbsBound::ZERO,
                    AbsBound::ZERO,
                    AbsBound::ZERO
                ],
                3,
                35,
            ),
            Err(BoundError::ArithmeticOverflow)
        );
    }

    #[test]
    fn addition_uses_triangle_inequality() {
        assert_eq!(
            AbsBound::new(17).add(AbsBound::new(23)),
            Ok(AbsBound::new(40))
        );
    }

    #[test]
    fn triangle_bound_applies_to_addition_and_subtraction() {
        // For either operation, |a +/- b| <= |a| + |b|.
        assert_eq!(
            AbsBound::new(17).add(AbsBound::new(23)),
            Ok(AbsBound::new(40))
        );
    }

    #[test]
    fn negacyclic_product_includes_ring_dimension_factor() {
        assert_eq!(
            AbsBound::new(3).negacyclic_product(AbsBound::new(5), 4),
            Ok(AbsBound::new(60))
        );
    }

    #[test]
    fn tensor_components_have_separate_cross_term_bounds() {
        let [d0, d1, d2] = tensor_component_bounds(
            AbsBound::new(2),
            AbsBound::new(3),
            AbsBound::new(5),
            AbsBound::new(7),
            4,
        )
        .unwrap();
        assert_eq!(d0, AbsBound::new(40));
        assert_eq!(d1, AbsBound::new(116));
        assert_eq!(d2, AbsBound::new(84));
    }

    #[test]
    fn multiplication_pre_rounding_bound_matches_exact_rational_ceiling() {
        // N=2, t=3, Q=35, Delta=11, r=2, M1=M2=M12=1.
        // K_num=N*M1*M2+M12=2*1*1+1=3.
        // K_int=floor(K_num/t)=floor(3/3)=1.
        // Reduced quotient term numerator with denominator Q*t:
        // t*(2*r*Q-r^2)*K_int = 3*136*1 = 408.
        // Floor term numerator t*Delta*r*M12=66; denominator Q*t=105.
        // ceil((408+66)/105)=5.
        assert_eq!(
            super::bfv_multiplication_pre_rounding_error_bound(2, 3, 35, 1, 1, 0, 0, 1,),
            Ok(5)
        );
    }

    #[test]
    fn multiplication_pre_rounding_zero_quotient_avoids_intermediate_overflow() {
        // K_num = N*M1*M2 = 2*2.6e9*2.5e9 = 13e18 < t,
        // hence K_int = floor(K_num/t) = 0.
        //
        // The old intermediate product:
        // (2*r*Q-r^2)*K_num
        // exceeds u128::MAX, even though the refined quotient
        // contribution and the final bound are both zero.
        let t = 13_100_000_000_000_000_000u128;
        let q = t + 1;

        assert_eq!(
            super::bfv_multiplication_pre_rounding_error_bound(
                2,
                t,
                q,
                2_600_000_000,
                2_500_000_000,
                0,
                0,
                0,
            ),
            Ok(0)
        );
    }

    #[test]
    fn multiplication_pre_rounding_bound_matches_independent_rational_oracle_exhaustively() {
        for n in 1u128..=3 {
            for t in 2u128..=10 {
                for q in t..=10 {
                    let delta = q / t;
                    let r = q % t;

                    for m1 in 0u128..=2 {
                        for m2 in 0u128..=2 {
                            for e1 in 0u128..=2 {
                                for e2 in 0u128..=2 {
                                    for m12 in 0u128..=2 {
                                        let cross = n * (delta * (m1 * e2 + m2 * e1) + e1 * e2);
                                        let k_num = n * m1 * m2 + m12;

                                        let numerator = t * t * cross
                                            + t * delta * r * m12
                                            + t * (2 * r * q - r * r) * (k_num / t);
                                        let denominator = q * t;

                                        let expected = numerator / denominator
                                            + u128::from(numerator % denominator != 0);

                                        let actual =
                                            super::bfv_multiplication_pre_rounding_error_bound(
                                                n as usize, t, q, m1, m2, e1, e2, m12,
                                            )
                                            .unwrap();

                                        assert_eq!(
                                            actual, expected,
                                            "N={n}, t={t}, Q={q}, M1={m1}, M2={m2}, E1={e1}, E2={e2}, M12={m12}"
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn multiplication_pre_rounding_bound_includes_phase_cross_terms() {
        // N=1, t=2, Q=8 => Delta=4,r=0.
        // C=4*(2*7+5*3)+1*3*7=137; t*C/Q=34.25.
        // Since r=0, the plaintext quotient contribution is a multiple
        // of Q and vanishes in the phase modulo Q. ceil(34.25)=35.
        assert_eq!(
            super::bfv_multiplication_pre_rounding_error_bound(1, 2, 8, 2, 5, 3, 7, 0,),
            Ok(35)
        );
    }

    #[test]
    fn multiplication_pre_rounding_bound_rejects_invalid_moduli() {
        assert_eq!(
            super::bfv_multiplication_pre_rounding_error_bound(2, 1, 35, 1, 1, 0, 0, 1,),
            Err(BoundError::InvalidModulus)
        );
        assert_eq!(
            super::bfv_multiplication_pre_rounding_error_bound(2, 35, 3, 1, 1, 0, 0, 1,),
            Err(BoundError::InvalidModulus)
        );
    }

    #[test]
    fn multiplication_pre_rounding_bound_rejects_overflow() {
        assert_eq!(
            super::bfv_multiplication_pre_rounding_error_bound(2, 3, 35, u128::MAX, 1, 1, 1, 1,),
            Err(BoundError::ArithmeticOverflow)
        );
    }

    #[test]
    fn five_component_phase_lift_includes_the_fourth_power_secret_term() {
        // N=2, t=3, Q=35, Delta=11, S=2.
        // Input 1 phase bound = 1 + 4 + 16 + 64 + 256 = 341;
        // Z1=floor(341/35)=9.
        // Input 2 has phase bound 0 and M2=1, so Z2=floor(11/35)=0.
        // E_lift = 3*2*(9*11) = 594.
        assert_eq!(
            super::bfv_phase_lift_error_bound_for_five_component_ciphertexts(
                2,
                3,
                35,
                2,
                [1, 1, 1, 1, 1],
                0,
                0,
                [0, 0, 0, 0, 0],
                1,
                0,
            ),
            Ok(594)
        );
    }

    #[test]
    fn five_component_phase_lift_is_zero_when_both_quotients_are_zero() {
        assert_eq!(
            super::bfv_phase_lift_error_bound_for_five_component_ciphertexts(
                2, 3, 35, 2, [0; 5], 1, 0, [0; 5], 1, 0,
            ),
            Ok(0)
        );
    }

    #[test]
    fn five_component_phase_lift_rejects_invalid_dimensions_and_moduli() {
        assert_eq!(
            super::bfv_phase_lift_error_bound_for_five_component_ciphertexts(
                0, 3, 35, 1, [1; 5], 1, 0, [1; 5], 1, 0,
            ),
            Err(BoundError::ZeroRingDimension)
        );
        assert_eq!(
            super::bfv_phase_lift_error_bound_for_five_component_ciphertexts(
                2, 1, 35, 1, [1; 5], 1, 0, [1; 5], 1, 0,
            ),
            Err(BoundError::InvalidModulus)
        );
        assert_eq!(
            super::bfv_phase_lift_error_bound_for_five_component_ciphertexts(
                2, 35, 3, 1, [1; 5], 1, 0, [1; 5], 1, 0,
            ),
            Err(BoundError::InvalidModulus)
        );
    }

    #[test]
    fn five_component_phase_lift_handles_zero_secret_without_intermediate_overflow() {
        // With S=0, all positive-degree phase components contribute zero.
        // The remaining numerator is below Q, so both lift quotients vanish.
        assert_eq!(
            super::bfv_phase_lift_error_bound_for_five_component_ciphertexts(
                2,
                2,
                u128::MAX,
                0,
                [0, 0, 0, 0, u128::MAX],
                0,
                0,
                [0; 5],
                0,
                0,
            ),
            Ok(0)
        );
    }

    #[test]
    fn five_component_phase_lift_detects_fourth_power_term_overflow() {
        assert_eq!(
            super::bfv_phase_lift_error_bound_for_five_component_ciphertexts(
                2,
                3,
                35,
                2,
                [0, 0, 0, 0, u128::MAX],
                0,
                0,
                [0; 5],
                0,
                0,
            ),
            Err(BoundError::ArithmeticOverflow)
        );
    }

    #[test]
    fn three_component_phase_lift_includes_the_squared_secret_term() {
        // N=2, t=3, Q=35, Delta=11, S=3.
        // Input 1 numerator: 17 + 2*2*3 + 2^2*1*3^2 + 11 = 76; Z1=2.
        // Input 2 numerator:  1 + 2*1*3 + 2^2*1*3^2 + 11 = 54; Z2=1.
        // E_lift = 3*2*(2*11 + 1*11 + 35*2*1) = 618.
        assert_eq!(
            super::bfv_phase_lift_error_bound_for_three_component_ciphertexts(
                2, 3, 35, 3, 17, 2, 1, 1, 0, 1, 1, 1, 1, 0,
            ),
            Ok(618)
        );
    }

    #[test]
    fn three_component_phase_lift_is_zero_when_both_quotients_are_zero() {
        assert_eq!(
            super::bfv_phase_lift_error_bound_for_three_component_ciphertexts(
                2, 3, 35, 3, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0,
            ),
            Ok(0)
        );
    }

    #[test]
    fn three_component_phase_lift_rejects_invalid_dimensions_and_moduli() {
        assert_eq!(
            super::bfv_phase_lift_error_bound_for_three_component_ciphertexts(
                0, 3, 35, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 0,
            ),
            Err(BoundError::ZeroRingDimension)
        );
        assert_eq!(
            super::bfv_phase_lift_error_bound_for_three_component_ciphertexts(
                2, 1, 35, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 0,
            ),
            Err(BoundError::InvalidModulus)
        );
        assert_eq!(
            super::bfv_phase_lift_error_bound_for_three_component_ciphertexts(
                2, 35, 3, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 0,
            ),
            Err(BoundError::InvalidModulus)
        );
    }

    #[test]
    fn three_component_phase_lift_detects_squared_component_overflow() {
        assert_eq!(
            super::bfv_phase_lift_error_bound_for_three_component_ciphertexts(
                2,
                3,
                35,
                1,
                0,
                0,
                u128::MAX,
                1,
                0,
                0,
                0,
                0,
                1,
                0,
            ),
            Err(BoundError::ArithmeticOverflow)
        );
    }

    #[test]
    fn phase_lift_bound_is_zero_when_both_lift_quotients_are_zero() {
        // N=2,t=3,Q=35,Delta=11,S=1. Both lift numerators are < Q.
        assert_eq!(
            super::bfv_phase_lift_error_bound(2, 3, 35, 1, 1, 1, 0, 0, 1, 1, 0, 0,),
            Ok(0)
        );
    }

    #[test]
    fn phase_lift_bound_covers_nonzero_lift_quotient_case() {
        // N=2,t=3,Q=35,Delta=11,S=3.
        // Input 1: B0=17,B1=2,M=1,E=0 => Z1=floor((17+12+11)/35)=1.
        // Input 2: B0=1,B1=15,M=1,E=0 => Z2=floor((1+90+11)/35)=2.
        // E_lift = 3*2*(1*11 + 2*11 + 35*1*2) = 618.
        assert_eq!(
            super::bfv_phase_lift_error_bound(2, 3, 35, 3, 17, 2, 1, 0, 1, 15, 1, 0,),
            Ok(618)
        );
    }

    #[test]
    fn two_component_phase_lift_bound_matches_integer_oracle() {
        const N: usize = 2;
        const T: i128 = 3;
        const Q: i128 = 35;
        const DELTA: i128 = Q / T;

        fn negacyclic(a: &[i128], b: &[i128]) -> Vec<i128> {
            let n = a.len();
            let mut out = vec![0i128; n];
            for i in 0..n {
                for j in 0..n {
                    let d = i + j;
                    out[d % n] += if d >= n { -a[i] * b[j] } else { a[i] * b[j] };
                }
            }
            out
        }

        fn max_abs(a: &[i128]) -> u128 {
            a.iter().map(|x| x.abs() as u128).max().unwrap_or(0)
        }

        fn centered(x: i128) -> i128 {
            let r = x.rem_euclid(Q);
            if r > (Q - 1) / 2 {
                r - Q
            } else {
                r
            }
        }

        struct Sample {
            b0: u128,
            b1: u128,
            m: u128,
            e: u128,
            z: Vec<i128>,
            error: Vec<i128>,
            message: Vec<i128>,
        }

        let polys = [
            vec![0, 0],
            vec![1, -1],
            vec![-2, 1],
            vec![3, -2],
            vec![-3, 3],
        ];
        let secrets = [
            vec![0, 0],
            vec![1, 0],
            vec![1, -1],
            vec![2, -1],
            vec![-2, 2],
        ];

        let mut samples = Vec::new();

        for c0 in &polys {
            for c1 in &polys {
                for secret in &secrets {
                    let mut phase = c0.clone();
                    for (x, y) in phase.iter_mut().zip(negacyclic(c1, secret)) {
                        *x += y;
                    }

                    for message in &polys {
                        let mut z = Vec::new();
                        let mut error = Vec::new();

                        for i in 0..N {
                            let residual = phase[i] - DELTA * message[i];
                            let e = centered(residual);
                            let quotient = (residual - e) / Q;
                            error.push(e);
                            z.push(quotient);
                        }

                        samples.push(Sample {
                            b0: max_abs(c0),
                            b1: max_abs(c1),
                            m: max_abs(message),
                            e: max_abs(&error),
                            z,
                            error,
                            message: message.clone(),
                        });
                    }
                }
            }
        }

        assert_eq!(samples.len(), 625);

        for a in &samples {
            for b in &samples {
                let bound = super::bfv_phase_lift_error_bound(
                    N, T as u128, Q as u128, 2, a.b0, a.b1, a.m, a.e, b.b0, b.b1, b.m, b.e,
                )
                .unwrap();

                let z1m2 = negacyclic(&a.z, &b.message);
                let z1e2 = negacyclic(&a.z, &b.error);
                let z2m1 = negacyclic(&b.z, &a.message);
                let z2e1 = negacyclic(&b.z, &a.error);
                let z1z2 = negacyclic(&a.z, &b.z);

                for i in 0..N {
                    let actual =
                        T * (DELTA * (z1m2[i] + z2m1[i]) + z1e2[i] + z2e1[i] + Q * z1z2[i]);

                    assert!(
                        actual.abs() as u128 <= bound,
                        "Two-component lift bound violation: actual={actual}, bound={bound}"
                    );
                }
            }
        }
    }

    #[test]
    fn centered_component_fallback_matches_explicit_half_modulus_bounds() {
        let automatic =
            super::bfv_phase_lift_error_bound_for_centered_components(2, 3, 35, 3, 1, 0, 1, 0);
        let explicit = super::bfv_phase_lift_error_bound(2, 3, 35, 3, 17, 17, 1, 0, 17, 17, 1, 0);
        assert_eq!(automatic, explicit);
        assert_eq!(automatic, Ok(2286));
    }

    #[test]
    fn phase_lift_bound_rejects_invalid_moduli_and_dimension() {
        assert_eq!(
            super::bfv_phase_lift_error_bound(0, 3, 35, 1, 1, 1, 1, 0, 1, 1, 1, 0,),
            Err(BoundError::ZeroRingDimension)
        );
        assert_eq!(
            super::bfv_phase_lift_error_bound(2, 1, 35, 1, 1, 1, 1, 0, 1, 1, 1, 0,),
            Err(BoundError::InvalidModulus)
        );
        assert_eq!(
            super::bfv_phase_lift_error_bound(2, 35, 3, 1, 1, 1, 1, 0, 1, 1, 1, 0,),
            Err(BoundError::InvalidModulus)
        );
    }

    #[test]
    fn phase_lift_bound_detects_arithmetic_overflow() {
        assert_eq!(
            super::bfv_phase_lift_error_bound(2, 3, 35, u128::MAX, 1, 1, 1, 0, 1, 1, 1, 0,),
            Err(BoundError::ArithmeticOverflow)
        );
    }

    #[test]
    fn weighted_rounding_bound_is_exact_in_doubled_units() {
        assert_eq!(super::twice_weighted_tensor_rounding_bound(2, 1), Ok(7));
        assert_eq!(super::twice_weighted_tensor_rounding_bound(1, 0), Ok(1));
    }

    #[test]
    fn strict_decoding_margin_accepts_positive_margin() {
        // 3*(0 + 3.5) + 1*1 = 11.5 < 25/2.
        assert_eq!(
            super::strict_tensor_decoding_margin_holds(2, 1, 0, 1, 3, 25, 1),
            Ok(true)
        );
    }

    #[test]
    fn strict_decoding_margin_rejects_equality() {
        // Doubled left side: 3*(0 + 3.5)*2 + 2*2*1 = 25 = Q.
        assert_eq!(
            super::strict_tensor_decoding_margin_holds(2, 1, 0, 2, 3, 25, 1),
            Ok(false)
        );
    }

    #[test]
    fn strict_decoding_margin_rejects_invalid_moduli() {
        assert_eq!(
            super::strict_tensor_decoding_margin_holds(2, 1, 0, 1, 1, 25, 0),
            Err(BoundError::InvalidModulus)
        );
        assert_eq!(
            super::strict_tensor_decoding_margin_holds(2, 1, 0, 1, 3, 25, 3),
            Err(BoundError::InvalidModulus)
        );
        assert_eq!(
            super::strict_tensor_decoding_margin_holds(2, 1, 0, 1, 3, 2, 0),
            Err(BoundError::InvalidModulus)
        );
        assert_eq!(
            super::strict_tensor_decoding_margin_holds(2, 1, 0, 1, 3, 26, 1),
            Err(BoundError::InvalidModulus)
        );
    }

    #[test]
    fn strict_decoding_margin_rejects_overflow() {
        assert_eq!(
            super::strict_tensor_decoding_margin_holds(2, u128::MAX, 0, 1, 3, 25, 1,),
            Err(BoundError::ArithmeticOverflow)
        );
    }

    #[test]
        #[test]
    fn modular_quotient_bound_matches_independent_integer_formula() {
        for n in 1u128..=3 {
            for t in 2u128..=6 {
                for q in t..=15 {
                    for secret in 0u128..=2 {
                        for m1 in 0u128..=2 {
                            for e1 in 0u128..=2 {
                                for m2 in 0u128..=2 {
                                    for e2 in 0u128..=2 {
                                        let delta = q / t;
                                        let phase_weight =
                                            1 + n * secret + n * n * secret * secret;
                                        let numerator = (q / 2) * phase_weight
                                            + n * (delta * m1 + e1) * (delta * m2 + e2);
                                        let expected = numerator / q;
                                        let actual = super::bfv_modular_tensor_quotient_bound(
                                            n as usize, t, q, secret, m1, e1, m2, e2,
                                        )
                                        .unwrap();
                                        assert_eq!(
                                            actual, expected,
                                            "N={n}, t={t}, Q={q}, S={secret}, M1={m1}, E1={e1}, M2={m2}, E2={e2}"
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn modular_quotient_bound_rejects_invalid_inputs_and_overflow() {
        assert_eq!(
            super::bfv_modular_tensor_quotient_bound(0, 3, 35, 1, 1, 0, 1, 0),
            Err(BoundError::ZeroRingDimension)
        );
        assert_eq!(
            super::bfv_modular_tensor_quotient_bound(2, 1, 35, 1, 1, 0, 1, 0),
            Err(BoundError::InvalidModulus)
        );
        assert_eq!(
            super::bfv_modular_tensor_quotient_bound(2, 35, 3, 1, 1, 0, 1, 0),
            Err(BoundError::InvalidModulus)
        );
        assert_eq!(
            super::bfv_modular_tensor_quotient_bound(
                2, 3, 35, u128::MAX, 1, 0, 1, 0,
            ),
            Err(BoundError::ArithmeticOverflow)
        );
    }

    #[test]
    fn modular_margin_accepts_positive_margin() {
        let report = super::bfv_modular_multiplication_margin(
            1, 0, 2, 100, 0, 0, 0, 0, 0,
        )
        .unwrap();
        assert_eq!(report.base_pre_rounding_error_bound, 0);
        assert_eq!(report.modular_quotient_bound, 0);
        assert_eq!(report.modular_quotient_error_bound, 0);
        assert_eq!(report.twice_rounding_error_bound, 1);
        assert_eq!(report.doubled_margin_lhs, 2);
        assert_eq!(report.doubled_margin_rhs, 100);
        assert!(report.holds);
    }

    #[test]
    fn modular_margin_rejects_exact_equality() {
        let report = super::bfv_modular_multiplication_margin(
            1, 0, 2, 2, 0, 0, 0, 0, 0,
        )
        .unwrap();
        assert_eq!(report.doubled_margin_lhs, 2);
        assert_eq!(report.doubled_margin_rhs, 2);
        assert!(!report.holds);
    }

    #[test]
    fn modular_margin_rejects_insufficient_margin() {
        let report = super::bfv_modular_multiplication_margin(
            1, 0, 2, 3, 0, 0, 0, 0, 1,
        )
        .unwrap();
        assert_eq!(report.doubled_margin_lhs, 4);
        assert_eq!(report.doubled_margin_rhs, 3);
        assert!(!report.holds);
    }

fn centered_component_margin_report_includes_phase_lift() {
        let report =
            super::bfv_multiplication_margin_with_centered_components(2, 3, 3, 35, 1, 1, 0, 0, 1)
                .unwrap();
        assert_eq!(report.pre_rounding_error_bound, 5);
        assert_eq!(report.phase_lift_error_bound, 2286);
        assert_eq!(report.combined_pre_rounding_error_bound, 2291);
        assert_eq!(report.doubled_margin_rhs, 35);
        assert!(!report.holds);
        assert!(report.doubled_margin_lhs >= report.doubled_margin_rhs);
    }

    #[test]
    fn centered_component_margin_report_accepts_a_zero_secret_toy_case() {
        let report =
            super::bfv_multiplication_margin_with_centered_components(1, 0, 2, 1000, 0, 0, 0, 0, 0)
                .unwrap();
        assert_eq!(report.phase_lift_error_bound, 0);
        assert!(report.holds);
        assert_eq!(report.doubled_margin_lhs, 2);
        assert_eq!(report.doubled_margin_rhs, 1000);
    }

    #[test]
    fn integrated_multiplication_margin_includes_phase_lift() {
        let report =
            super::bfv_multiplication_margin_with_centered_components(2, 3, 3, 35, 1, 1, 0, 0, 1)
                .unwrap();

        assert!(report.pre_rounding_error_bound < report.doubled_margin_rhs);
        assert!(report.phase_lift_error_bound > 0);
        assert!(!report.holds);

        assert_eq!(
            super::bfv_multiplication_decoding_margin_holds(2, 3, 3, 35, 1, 1, 0, 0, 1,),
            Ok(false)
        );
    }

    #[test]
    fn integrated_multiplication_margin_accepts_a_valid_positive_margin() {
        // Zero message/error bounds isolate the rounding term; Q=8,t=2,S=0.
        assert_eq!(
            super::bfv_multiplication_decoding_margin_holds(1, 0, 2, 8, 0, 0, 0, 0, 0,),
            Ok(true)
        );
    }

    #[test]
    fn integrated_multiplication_margin_rejects_equality() {
        // Q=t=2 gives Delta=1,r=0. With N=1,S=0 and all
        // message/error bounds zero, doubled lhs equals Q exactly.
        assert_eq!(
            super::bfv_multiplication_decoding_margin_holds(1, 0, 2, 2, 0, 0, 0, 0, 0,),
            Ok(false)
        );
    }

    #[test]
    fn integrated_multiplication_margin_propagates_invalid_moduli() {
        assert_eq!(
            super::bfv_multiplication_decoding_margin_holds(1, 0, 3, 2, 0, 0, 0, 0, 0,),
            Err(BoundError::InvalidModulus)
        );
    }

    #[test]
    fn integrated_multiplication_margin_propagates_overflow() {
        assert_eq!(
            super::bfv_multiplication_decoding_margin_holds(1, u128::MAX, 2, 8, 0, 0, 0, 0, 0,),
            Err(BoundError::ArithmeticOverflow)
        );
    }

    #[test]
    fn rejects_zero_ring_dimension() {
        assert_eq!(
            AbsBound::new(1).negacyclic_product(AbsBound::new(1), 0),
            Err(BoundError::ZeroRingDimension)
        );
    }

    #[test]
    fn rejects_arithmetic_overflow() {
        assert_eq!(
            AbsBound::new(u128::MAX).add(AbsBound::new(1)),
            Err(BoundError::ArithmeticOverflow)
        );
        assert_eq!(
            AbsBound::new(u128::MAX).negacyclic_product(AbsBound::new(2), 1),
            Err(BoundError::ArithmeticOverflow)
        );
    }
}

#[cfg(test)]
mod encryption_error_bound_tests {
    use super::*;

    #[test]
    fn derives_general_encryption_phase_error_bound() {
        let bound = bfv_encryption_phase_error_bound(
            4,
            AbsBound::new(2),
            AbsBound::new(3),
            AbsBound::new(5),
            AbsBound::new(7),
            AbsBound::new(2),
        )
        .unwrap();

        // 4*2*3 + 5 + 4*7*2 = 85.
        assert_eq!(bound, AbsBound::new(85));
    }

    #[test]
    fn candidate_ternary_and_cbd_supports_give_two_n_plus_one_eta() {
        let n = 4u128;
        let eta = 3u128;

        let bound = bfv_encryption_phase_error_bound(
            n as usize,
            AbsBound::new(eta),
            AbsBound::new(1),
            AbsBound::new(eta),
            AbsBound::new(eta),
            AbsBound::new(1),
        )
        .unwrap();

        assert_eq!(bound, AbsBound::new((2 * n + 1) * eta));
        assert_eq!(bound, AbsBound::new(27));
    }

    #[test]
    fn rejects_zero_ring_dimension() {
        let result = bfv_encryption_phase_error_bound(
            0,
            AbsBound::new(1),
            AbsBound::new(1),
            AbsBound::new(1),
            AbsBound::new(1),
            AbsBound::new(1),
        );

        assert_eq!(result, Err(BoundError::ZeroRingDimension));
    }

    #[test]
    fn detects_arithmetic_overflow() {
        let result = bfv_encryption_phase_error_bound(
            2,
            AbsBound::new(u128::MAX),
            AbsBound::new(2),
            AbsBound::new(1),
            AbsBound::new(1),
            AbsBound::new(1),
        );

        assert_eq!(result, Err(BoundError::ArithmeticOverflow));
    }
}

#[cfg(test)]
mod initial_decryption_margin_tests {
    use super::*;

    #[test]
    fn initial_margin_accepts_strictly_valid_case() {
        assert_eq!(
            bfv_initial_decryption_margin_holds(AbsBound::new(1), 3, 11),
            Ok(true)
        );
    }

    #[test]
    fn initial_margin_rejects_insufficient_margin() {
        assert_eq!(
            bfv_initial_decryption_margin_holds(AbsBound::new(2), 3, 11),
            Ok(false)
        );
    }

    #[test]
    fn initial_margin_uses_strict_inequality() {
        // 2*(2*2) == 8, which is not less than Q=8.
        assert_eq!(
            bfv_initial_decryption_margin_holds(AbsBound::new(2), 2, 8),
            Ok(false)
        );
    }

    #[test]
    fn initial_margin_rejects_invalid_moduli() {
        assert_eq!(
            bfv_initial_decryption_margin_holds(AbsBound::new(1), 1, 8),
            Err(BoundError::InvalidModulus)
        );
        assert_eq!(
            bfv_initial_decryption_margin_holds(AbsBound::new(1), 5, 4),
            Err(BoundError::InvalidModulus)
        );
    }

    #[test]
    fn initial_margin_accepts_zero_remainder() {
        assert_eq!(
            bfv_initial_decryption_margin_holds(AbsBound::new(1), 4, 12),
            Ok(true)
        );
    }

    #[test]
    fn initial_margin_accepts_zero_encryption_error() {
        assert_eq!(
            bfv_initial_decryption_margin_holds(AbsBound::ZERO, 3, 11),
            Ok(true)
        );
    }

    #[test]
    fn initial_margin_matches_exhaustive_integer_oracle() {
        for t in 2u128..=40 {
            for q in t..=160 {
                for error in 0u128..=80 {
                    let remainder = q % t;
                    let message_bound = t / 2;
                    let expected = 2 * (t * error + remainder * message_bound) < q;

                    let actual =
                        bfv_initial_decryption_margin_holds(AbsBound::new(error), t, q).unwrap();

                    assert_eq!(actual, expected, "Mismatch: t={t}, Q={q}, E_enc={error}");
                }
            }
        }
    }

    #[test]
    fn encryption_error_bound_composes_with_initial_decryption_margin() {
        let n = 4usize;
        let eta = 3u128;

        let encryption_error = bfv_encryption_phase_error_bound(
            n,
            AbsBound::new(eta),
            AbsBound::new(1),
            AbsBound::new(eta),
            AbsBound::new(eta),
            AbsBound::new(1),
        )
        .unwrap();

        assert_eq!(encryption_error, AbsBound::new(27));
        assert_eq!(encryption_error, AbsBound::new((2 * n as u128 + 1) * eta));

        assert_eq!(
            bfv_initial_decryption_margin_holds(encryption_error, 3, 100),
            Ok(false)
        );

        assert_eq!(
            bfv_initial_decryption_margin_holds(encryption_error, 3, 200),
            Ok(true)
        );
    }

    #[test]
    fn initial_margin_detects_overflow() {
        assert_eq!(
            bfv_initial_decryption_margin_holds(AbsBound::new(2), u128::MAX, u128::MAX),
            Err(BoundError::ArithmeticOverflow)
        );
    }

    #[test]
    fn integrated_multiplication_recurrence_matches_exact_scalar_oracle() {
        const N: usize = 1;
        const T: i128 = 5;
        const Q: i128 = 37;
        const DELTA: i128 = Q / T;
        const REMAINDER: i128 = Q % T;
        const SECRET: i128 = 1;

        fn centered(value: i128, modulus: i128) -> i128 {
            let residue = value.rem_euclid(modulus);
            if residue > (modulus - 1) / 2 {
                residue - modulus
            } else {
                residue
            }
        }

        fn round_ties_positive(value: i128, modulus: i128) -> i128 {
            (2 * value + modulus).div_euclid(2 * modulus)
        }

        #[derive(Clone)]
        struct Sample {
            c0: i128,
            c1: i128,
            message: i128,
            error: i128,
            quotient: i128,
            phase: i128,
            approximate_phase: i128,
        }

        let components = [-18, -10, -2, 0, 2, 10, 18];
        let messages = [-2, -1, 0, 1, 2];
        let mut samples = Vec::new();

        for &c0 in &components {
            for &c1 in &components {
                for &message in &messages {
                    let phase = c0 + c1 * SECRET;
                    let residual = phase - DELTA * message;
                    let error = centered(residual, Q);
                    let quotient = (residual - error) / Q;
                    let approximate_phase = DELTA * message + error;

                    assert_eq!(phase, approximate_phase + Q * quotient);

                    samples.push(Sample {
                        c0,
                        c1,
                        message,
                        error,
                        quotient,
                        phase,
                        approximate_phase,
                    });
                }
            }
        }

        let twice_rounding = 1 + N as i128 * SECRET + (N as i128) * (N as i128) * SECRET * SECRET;

        let mut saw_nonzero_plaintext_quotient = false;
        let mut saw_nonzero_phase_lift = false;
        let mut saw_nonzero_rounding = false;
        let mut saw_positive_margin = false;

        for a in &samples {
            for b in &samples {
                let product = a.message * b.message;
                let product_message = centered(product, T);
                let plaintext_quotient = (product - product_message) / T;

                saw_nonzero_plaintext_quotient |= plaintext_quotient != 0;

                let report = super::bfv_multiplication_margin_with_centered_components(
                    N,
                    SECRET as u128,
                    T as u128,
                    Q as u128,
                    a.message.abs() as u128,
                    b.message.abs() as u128,
                    a.error.abs() as u128,
                    b.error.abs() as u128,
                    product_message.abs() as u128,
                )
                .unwrap();

                // Direct integer tensor product and componentwise
                // scale-and-round, using ties toward positive infinity.
                let d0 = a.c0 * b.c0;
                let d1 = a.c0 * b.c1 + a.c1 * b.c0;
                let d2 = a.c1 * b.c1;

                let rounded0 = round_ties_positive(T * d0, Q);
                let rounded1 = round_ties_positive(T * d1, Q);
                let rounded2 = round_ties_positive(T * d2, Q);

                let output_phase = rounded0 + rounded1 * SECRET + rounded2 * SECRET * SECRET;
                let actual_error = output_phase - DELTA * product_message;

                // Independent exact decomposition of the pre-rounding
                // discrepancy, phase lift, and componentwise rounding.
                let pre_numerator = T * a.approximate_phase * b.approximate_phase
                    - Q * DELTA * product_message
                    - Q * Q * plaintext_quotient;

                let lift_polynomial = a.quotient * b.approximate_phase
                    + b.quotient * a.approximate_phase
                    + Q * a.quotient * b.quotient;

                let lift_error = T * lift_polynomial;
                let rounding_numerator = Q * output_phase - T * a.phase * b.phase;

                // The Q*k term is removed because the phase is considered
                // modulo Q.
                let reduced_error = actual_error - Q * plaintext_quotient;

                assert_eq!(
                    Q * reduced_error,
                    pre_numerator + Q * lift_error + rounding_numerator
                );

                assert!(
                    pre_numerator.abs() <= report.pre_rounding_error_bound as i128 * Q,
                    "Pre-rounding discrepancy exceeded its bound"
                );

                assert!(
                    lift_error.abs() <= report.phase_lift_error_bound as i128,
                    "Phase-lift contribution exceeded its bound"
                );

                assert!(
                    2 * rounding_numerator.abs() <= twice_rounding * Q,
                    "Weighted component-rounding error exceeded its bound"
                );

                saw_nonzero_phase_lift |= lift_error != 0;
                saw_nonzero_rounding |= rounding_numerator != 0;

                assert_eq!(
                    report.combined_pre_rounding_error_bound,
                    report.pre_rounding_error_bound + report.phase_lift_error_bound
                );

                assert!(
                    2 * reduced_error.abs()
                        <= 2 * report.combined_pre_rounding_error_bound as i128 + twice_rounding,
                    "Complete multiplication recurrence failed"
                );

                let centered_final_error = centered(actual_error, Q);

                assert!(centered_final_error.abs() <= reduced_error.abs());

                // Independently reconstruct the strict doubled margin.
                let expected_lhs = T
                    * (2 * report.combined_pre_rounding_error_bound as i128 + twice_rounding)
                    + 2 * product_message.abs() * REMAINDER;

                assert_eq!(report.doubled_margin_lhs as i128, expected_lhs);
                assert_eq!(report.doubled_margin_rhs, Q as u128);
                assert_eq!(report.holds, expected_lhs < Q);

                if report.holds {
                    saw_positive_margin = true;

                    assert!(
                        2 * (T * centered_final_error.abs() + product_message.abs() * REMAINDER)
                            < Q,
                        "A positive sufficient margin failed on the exact phase"
                    );
                }
            }
        }

        assert!(saw_nonzero_plaintext_quotient);
        assert!(saw_nonzero_phase_lift);
        assert!(saw_nonzero_rounding);
        assert!(saw_positive_margin);
    }

    #[test]
    fn integrated_multiplication_recurrence_matches_negacyclic_oracle_n2() {
        const N: usize = 2;
        const T: i128 = 3;
        const Q: i128 = 35;
        const DELTA: i128 = Q / T;
        const REMAINDER: i128 = Q % T;
        const SECRET_BOUND: u128 = 2;

        fn negacyclic(a: &[i128], b: &[i128]) -> Vec<i128> {
            let n = a.len();
            let mut out = vec![0i128; n];
            for i in 0..n {
                for j in 0..n {
                    let d = i + j;
                    out[d % n] += if d >= n { -a[i] * b[j] } else { a[i] * b[j] };
                }
            }
            out
        }

        fn centered(x: i128, modulus: i128) -> i128 {
            let r = x.rem_euclid(modulus);
            if r > (modulus - 1) / 2 {
                r - modulus
            } else {
                r
            }
        }

        fn round_ties_positive(value: i128, modulus: i128) -> i128 {
            (2 * value + modulus).div_euclid(2 * modulus)
        }

        fn max_abs(a: &[i128]) -> u128 {
            a.iter().map(|x| x.abs() as u128).max().unwrap_or(0)
        }

        fn add(a: &[i128], b: &[i128]) -> Vec<i128> {
            a.iter().zip(b).map(|(x, y)| x + y).collect()
        }

        fn sub(a: &[i128], b: &[i128]) -> Vec<i128> {
            a.iter().zip(b).map(|(x, y)| x - y).collect()
        }

        fn scale(a: &[i128], k: i128) -> Vec<i128> {
            a.iter().map(|x| x * k).collect()
        }

        #[derive(Clone)]
        struct Sample {
            c0: Vec<i128>,
            c1: Vec<i128>,
            message: Vec<i128>,
            error: Vec<i128>,
            quotient: Vec<i128>,
            phase: Vec<i128>,
            approximate_phase: Vec<i128>,
        }

        let polys = [
            vec![0, 0],
            vec![1, -1],
            vec![-2, 1],
            vec![3, -2],
            vec![-3, 3],
        ];

        let secrets = [
            vec![0, 0],
            vec![1, 0],
            vec![1, -1],
            vec![2, -1],
            vec![-2, 2],
        ];

        let twice_rounding = 1
            + N as i128 * SECRET_BOUND as i128
            + (N as i128) * (N as i128) * SECRET_BOUND as i128 * SECRET_BOUND as i128;

        let mut total_checks = 0usize;
        let mut saw_nonzero_plaintext_quotient = false;
        let mut saw_nonzero_lift = false;
        let mut saw_zero_lift_quotients = false;
        let mut saw_nonzero_rounding = false;

        for secret in &secrets {
            let mut samples = Vec::new();

            for c0 in &polys {
                for c1 in &polys {
                    for message in &polys {
                        let phase = add(c0, &negacyclic(c1, secret));
                        let residual = sub(&phase, &scale(message, DELTA));

                        let error: Vec<i128> = residual.iter().map(|x| centered(*x, Q)).collect();
                        let quotient: Vec<i128> = residual
                            .iter()
                            .zip(&error)
                            .map(|(x, e)| (x - e) / Q)
                            .collect();
                        let approximate_phase = add(&scale(message, DELTA), &error);

                        assert_eq!(phase, add(&approximate_phase, &scale(&quotient, Q)));

                        samples.push(Sample {
                            c0: c0.clone(),
                            c1: c1.clone(),
                            message: message.clone(),
                            error,
                            quotient,
                            phase,
                            approximate_phase,
                        });
                    }
                }
            }

            for a in &samples {
                for b in &samples {
                    let raw_message_product = negacyclic(&a.message, &b.message);
                    let product_message: Vec<i128> = raw_message_product
                        .iter()
                        .map(|x| centered(*x, T))
                        .collect();
                    let plaintext_quotient: Vec<i128> = raw_message_product
                        .iter()
                        .zip(&product_message)
                        .map(|(x, m)| (x - m) / T)
                        .collect();

                    saw_nonzero_plaintext_quotient |= plaintext_quotient.iter().any(|x| *x != 0);

                    let report = super::bfv_multiplication_margin_with_centered_components(
                        N,
                        SECRET_BOUND,
                        T as u128,
                        Q as u128,
                        max_abs(&a.message),
                        max_abs(&b.message),
                        max_abs(&a.error),
                        max_abs(&b.error),
                        max_abs(&product_message),
                    )
                    .unwrap();

                    let d0 = negacyclic(&a.c0, &b.c0);
                    let d1 = add(&negacyclic(&a.c0, &b.c1), &negacyclic(&a.c1, &b.c0));
                    let d2 = negacyclic(&a.c1, &b.c1);

                    let rounded0: Vec<i128> = scale(&d0, T)
                        .iter()
                        .map(|x| round_ties_positive(*x, Q))
                        .collect();
                    let rounded1: Vec<i128> = scale(&d1, T)
                        .iter()
                        .map(|x| round_ties_positive(*x, Q))
                        .collect();
                    let rounded2: Vec<i128> = scale(&d2, T)
                        .iter()
                        .map(|x| round_ties_positive(*x, Q))
                        .collect();

                    let secret_squared = negacyclic(secret, secret);
                    let output_phase = add(
                        &add(&rounded0, &negacyclic(&rounded1, secret)),
                        &negacyclic(&rounded2, &secret_squared),
                    );

                    let actual_error = sub(&output_phase, &scale(&product_message, DELTA));
                    let reduced_error = sub(&actual_error, &scale(&plaintext_quotient, Q));

                    let approximate_product =
                        negacyclic(&a.approximate_phase, &b.approximate_phase);
                    let pre_numerator = sub(
                        &sub(
                            &scale(&approximate_product, T),
                            &scale(&product_message, Q * DELTA),
                        ),
                        &scale(&plaintext_quotient, Q * Q),
                    );

                    let lift_polynomial = add(
                        &add(
                            &negacyclic(&a.quotient, &b.approximate_phase),
                            &negacyclic(&b.quotient, &a.approximate_phase),
                        ),
                        &scale(&negacyclic(&a.quotient, &b.quotient), Q),
                    );
                    let lift_error = scale(&lift_polynomial, T);

                    if a.quotient.iter().all(|x| *x == 0) && b.quotient.iter().all(|x| *x == 0) {
                        saw_zero_lift_quotients = true;
                    }

                    let exact_phase_product = negacyclic(&a.phase, &b.phase);
                    let rounding_numerator =
                        sub(&scale(&output_phase, Q), &scale(&exact_phase_product, T));

                    assert_eq!(
                        scale(&reduced_error, Q),
                        add(
                            &add(&pre_numerator, &scale(&lift_error, Q)),
                            &rounding_numerator,
                        )
                    );

                    assert!(
                        max_abs(&pre_numerator) <= report.pre_rounding_error_bound * Q as u128,
                        "Pre-rounding discrepancy exceeded its bound"
                    );
                    assert!(
                        max_abs(&lift_error) <= report.phase_lift_error_bound,
                        "Phase-lift contribution exceeded its bound"
                    );
                    assert!(
                        2 * max_abs(&rounding_numerator) <= twice_rounding as u128 * Q as u128,
                        "Weighted component-rounding error exceeded its bound"
                    );

                    saw_nonzero_lift |= lift_error.iter().any(|x| *x != 0);
                    saw_nonzero_rounding |= rounding_numerator.iter().any(|x| *x != 0);

                    assert_eq!(
                        report.combined_pre_rounding_error_bound,
                        report.pre_rounding_error_bound + report.phase_lift_error_bound
                    );

                    assert!(
                        2 * max_abs(&reduced_error)
                            <= 2 * report.combined_pre_rounding_error_bound
                                + twice_rounding as u128,
                        "Complete multiplication recurrence failed"
                    );

                    let centered_final_error: Vec<i128> =
                        actual_error.iter().map(|x| centered(*x, Q)).collect();

                    assert!(max_abs(&centered_final_error) <= max_abs(&reduced_error));

                    let expected_lhs = T as u128
                        * (2 * report.combined_pre_rounding_error_bound + twice_rounding as u128)
                        + 2 * max_abs(&product_message) * REMAINDER as u128;

                    assert_eq!(report.doubled_margin_lhs, expected_lhs);
                    assert_eq!(report.doubled_margin_rhs, Q as u128);
                    assert_eq!(report.holds, expected_lhs < Q as u128);

                    if report.holds {
                        assert!(
                            2 * (T as u128 * max_abs(&centered_final_error)
                                + max_abs(&product_message) * REMAINDER as u128)
                                < Q as u128,
                            "A positive sufficient margin failed on the exact phase"
                        );
                    }

                    total_checks += N;
                }
            }
        }

        assert_eq!(total_checks, 156_250);
        assert!(saw_nonzero_plaintext_quotient);
        assert!(saw_nonzero_lift);
        assert!(saw_zero_lift_quotients);
        assert!(saw_nonzero_rounding);
    }

    #[test]
    fn three_component_phase_lift_bound_matches_integer_oracle() {
        const N: usize = 2;
        const T: i128 = 3;
        const Q: i128 = 35;
        const DELTA: i128 = Q / T;

        fn negacyclic(a: &[i128], b: &[i128]) -> Vec<i128> {
            let n = a.len();
            let mut out = vec![0i128; n];
            for i in 0..n {
                for j in 0..n {
                    let d = i + j;
                    out[d % n] += if d >= n { -a[i] * b[j] } else { a[i] * b[j] };
                }
            }
            out
        }

        fn max_abs(a: &[i128]) -> u128 {
            a.iter().map(|x| x.abs() as u128).max().unwrap_or(0)
        }

        fn centered(x: i128) -> i128 {
            let r = x.rem_euclid(Q);
            if r > (Q - 1) / 2 {
                r - Q
            } else {
                r
            }
        }

        struct Sample {
            b0: u128,
            b1: u128,
            b2: u128,
            m: u128,
            e: u128,
            z: Vec<i128>,
            error: Vec<i128>,
            message: Vec<i128>,
        }

        let polys = [
            vec![0, 0],
            vec![1, -1],
            vec![-2, 1],
            vec![3, -2],
            vec![-3, 3],
        ];

        let secrets = [
            vec![0, 0],
            vec![1, 0],
            vec![1, -1],
            vec![2, -1],
            vec![-2, 2],
        ];

        let mut samples = Vec::new();

        for c0 in &polys {
            for c1 in &polys {
                for c2 in &polys {
                    for secret in &secrets {
                        let s2 = negacyclic(secret, secret);
                        let mut phase = c0.clone();

                        for (x, y) in phase.iter_mut().zip(negacyclic(c1, secret)) {
                            *x += y;
                        }
                        for (x, y) in phase.iter_mut().zip(negacyclic(c2, &s2)) {
                            *x += y;
                        }

                        for message in &polys {
                            let mut z = Vec::new();
                            let mut error = Vec::new();

                            for i in 0..N {
                                let residual = phase[i] - DELTA * message[i];
                                let e = centered(residual);
                                let quotient = (residual - e) / Q;
                                error.push(e);
                                z.push(quotient);
                            }

                            samples.push(Sample {
                                b0: max_abs(c0),
                                b1: max_abs(c1),
                                b2: max_abs(c2),
                                m: max_abs(message),
                                e: max_abs(&error),
                                z,
                                error,
                                message: message.clone(),
                            });
                        }
                    }
                }
            }
        }

        for a in &samples {
            for b in &samples {
                let bound = super::bfv_phase_lift_error_bound_for_three_component_ciphertexts(
                    N, T as u128, Q as u128, 2, a.b0, a.b1, a.b2, a.m, a.e, b.b0, b.b1, b.b2, b.m,
                    b.e,
                )
                .unwrap();

                let z1e2 = negacyclic(&a.z, &b.error);
                let z2e1 = negacyclic(&b.z, &a.error);
                let z1z2 = negacyclic(&a.z, &b.z);
                let z1m2 = negacyclic(&a.z, &b.message);
                let z2m1 = negacyclic(&b.z, &a.message);

                for i in 0..N {
                    let actual =
                        T * (DELTA * (z1m2[i] + z2m1[i]) + z1e2[i] + z2e1[i] + Q * z1z2[i]);

                    assert!(
                        actual.abs() as u128 <= bound,
                        "Lift bound violation: actual={actual}, bound={bound}"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod five_component_phase_lift_oracle_tests {
    use super::bfv_phase_lift_error_bound_for_five_component_ciphertexts;

    const N: usize = 2;
    const T: i128 = 3;
    const Q: i128 = 35;
    const DELTA: i128 = Q / T;
    const S: u128 = 2;

    fn negacyclic(a: &[i128], b: &[i128]) -> Vec<i128> {
        let mut out = vec![0i128; N];
        for i in 0..N {
            for j in 0..N {
                let d = i + j;
                let product = a[i] * b[j];
                out[d % N] += if d >= N { -product } else { product };
            }
        }
        out
    }

    fn max_abs(a: &[i128]) -> u128 {
        a.iter().map(|x| x.abs() as u128).max().unwrap_or(0)
    }

    fn centered(x: i128) -> i128 {
        let r = x.rem_euclid(Q);
        if r > (Q - 1) / 2 {
            r - Q
        } else {
            r
        }
    }

    fn add_scaled(a: &[i128], b: &[i128], scale: i128) -> Vec<i128> {
        (0..N).map(|i| a[i] + scale * b[i]).collect()
    }

    struct Sample {
        component_bounds: [u128; 5],
        message_bound: u128,
        error_bound: u128,
        quotient: Vec<i128>,
        scaled_message_error: Vec<i128>,
    }

    #[test]
    fn five_component_phase_lift_bound_matches_independent_integer_oracle() {
        let polys = [vec![0, 0], vec![1, -1], vec![-2, 1]];

        let secrets = [vec![0, 0], vec![1, -1]];

        let messages = [vec![0, 0], vec![1, -1]];

        let mut samples = Vec::new();
        let mut saw_zero_quotient = false;
        let mut saw_nonzero_quotient = false;

        for c0 in &polys {
            for c1 in &polys {
                for c2 in &polys {
                    for c3 in &polys {
                        for c4 in &polys {
                            let components =
                                [c0.clone(), c1.clone(), c2.clone(), c3.clone(), c4.clone()];

                            let component_bounds = [
                                max_abs(c0),
                                max_abs(c1),
                                max_abs(c2),
                                max_abs(c3),
                                max_abs(c4),
                            ];

                            for secret in &secrets {
                                let mut powers = vec![vec![1, 0], secret.clone()];

                                for degree in 2..5 {
                                    let next = negacyclic(&powers[degree - 1], secret);
                                    powers.push(next);
                                }

                                let mut phase = components[0].clone();

                                for degree in 1..5 {
                                    let term = negacyclic(&components[degree], &powers[degree]);
                                    phase = add_scaled(&phase, &term, 1);
                                }

                                for message in &messages {
                                    let mut quotient = Vec::new();
                                    let mut error = Vec::new();

                                    for i in 0..N {
                                        let residual = phase[i] - DELTA * message[i];
                                        let e = centered(residual);
                                        let z = (residual - e) / Q;

                                        error.push(e);
                                        quotient.push(z);
                                    }

                                    saw_zero_quotient |= quotient.iter().all(|&z| z == 0);
                                    saw_nonzero_quotient |= quotient.iter().any(|&z| z != 0);

                                    let scaled_message_error = add_scaled(&error, message, DELTA);

                                    samples.push(Sample {
                                        component_bounds,
                                        message_bound: max_abs(message),
                                        error_bound: max_abs(&error),
                                        quotient,
                                        scaled_message_error,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }

        assert!(saw_zero_quotient, "El corpus debe incluir cocientes nulos.");
        assert!(
            saw_nonzero_quotient,
            "El corpus debe incluir cocientes no nulos."
        );

        let mut saw_nonzero_lift = false;
        let mut checked_coefficients = 0usize;

        for a in &samples {
            for b in &samples {
                let bound = bfv_phase_lift_error_bound_for_five_component_ciphertexts(
                    N,
                    T as u128,
                    Q as u128,
                    S,
                    a.component_bounds,
                    a.message_bound,
                    a.error_bound,
                    b.component_bounds,
                    b.message_bound,
                    b.error_bound,
                )
                .unwrap();

                // Oracle: t * (z1*A2 + z2*A1 + Q*z1*z2),
                // computed directly in Z[X]/(X^N + 1).
                let z1a2 = negacyclic(&a.quotient, &b.scaled_message_error);
                let z2a1 = negacyclic(&b.quotient, &a.scaled_message_error);
                let z1z2 = negacyclic(&a.quotient, &b.quotient);

                for i in 0..N {
                    let actual = T * (z1a2[i] + z2a1[i] + Q * z1z2[i]);

                    saw_nonzero_lift |= actual != 0;
                    checked_coefficients += 1;

                    assert!(
                        actual.abs() as u128 <= bound,
                        "Five-component phase-lift violation: \
                         actual={actual}, bound={bound}, coefficient={i}"
                    );
                }
            }
        }

        assert!(
            saw_nonzero_lift,
            "El corpus debe producir phase lifts no nulos."
        );
        assert_eq!(checked_coefficients, samples.len() * samples.len() * N);

        println!(
            "Five-component oracle: {} samples, {} coefficient checks passed.",
            samples.len(),
            checked_coefficients
        );
    }
}
