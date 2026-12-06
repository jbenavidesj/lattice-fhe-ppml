//! Conservative coefficientwise absolute-bound arithmetic for doctoral Paper 1.
//!
//! These primitives are the arithmetic substrate for a later BFV noise ledger.
//! They do not, by themselves, model encryption error, decryption phase noise,
//! plaintext wrap terms, or the selected BFV variant.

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
        self.0.checked_add(rhs.0)
            .map(Self)
            .ok_or(BoundError::ArithmeticOverflow)
    }

    /// Bound for one coefficient of a negacyclic product:
    /// ||f*g||_infinity <= N * ||f||_infinity * ||g||_infinity.
    pub fn negacyclic_product(
        self,
        rhs: Self,
        ring_dimension: usize,
    ) -> Result<Self, BoundError> {
        if ring_dimension == 0 {
            return Err(BoundError::ZeroRingDimension);
        }
        let n = u128::try_from(ring_dimension)
            .map_err(|_| BoundError::DimensionOverflow)?;
        self.0.checked_mul(rhs.0)
            .and_then(|v| v.checked_mul(n))
            .map(Self)
            .ok_or(BoundError::ArithmeticOverflow)
    }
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
    let n = u128::try_from(ring_dimension)
        .map_err(|_| BoundError::DimensionOverflow)?;
    let ns = n.checked_mul(secret_coefficient_bound)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let n2s2 = n.checked_mul(n)
        .and_then(|v| v.checked_mul(secret_coefficient_bound))
        .and_then(|v| v.checked_mul(secret_coefficient_bound))
        .ok_or(BoundError::ArithmeticOverflow)?;
    1u128.checked_add(ns)
        .and_then(|v| v.checked_add(n2s2))
        .ok_or(BoundError::ArithmeticOverflow)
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
    if plaintext_modulus < 2 || ciphertext_modulus < 2
        || scale_remainder >= plaintext_modulus
    {
        return Err(BoundError::InvalidModulus);
    }

    let twice_rounding = twice_weighted_tensor_rounding_bound(
        ring_dimension, secret_coefficient_bound,
    )?;
    let twice_pre_error = pre_rounding_error_bound.checked_mul(2)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let twice_total_error = twice_pre_error.checked_add(twice_rounding)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let scaled_error = plaintext_modulus.checked_mul(twice_total_error)
        .ok_or(BoundError::ArithmeticOverflow)?;
    let message_remainder = plaintext_coefficient_bound
        .checked_mul(scale_remainder)
        .and_then(|v| v.checked_mul(2))
        .ok_or(BoundError::ArithmeticOverflow)?;
    let lhs = scaled_error.checked_add(message_remainder)
        .ok_or(BoundError::ArithmeticOverflow)?;

    Ok(lhs < ciphertext_modulus)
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

#[cfg(test)]
mod tests {
    use super::{tensor_component_bounds, AbsBound, BoundError};

    #[test]
    fn addition_uses_triangle_inequality() {
        assert_eq!(
            AbsBound::new(17).add(AbsBound::new(23)),
            Ok(AbsBound::new(40))
        );
    }

    #[test]
    fn subtraction_uses_same_absolute_bound_as_addition() {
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
        ).unwrap();
        assert_eq!(d0, AbsBound::new(40));
        assert_eq!(d1, AbsBound::new(116));
        assert_eq!(d2, AbsBound::new(84));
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
    }

    #[test]
    fn strict_decoding_margin_rejects_overflow() {
        assert_eq!(
            super::strict_tensor_decoding_margin_holds(
                2, u128::MAX, 0, 1, 3, 25, 1,
            ),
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
