//! Exact BFV coefficient scale-and-round reference for doctoral Paper 1.
//!
//! Reconstructs each centered integer tensor coefficient from its QP residues,
//! computes round(t*d/Q) with integer arithmetic (ties toward positive infinity), and
//! returns residues in Q. This is a correctness oracle, not an optimized RNS
//! implementation or a complete BFV multiplication pipeline.

use crate::big_uint32::BigUint32;
use core::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BfvScaleRoundError {
    EmptyBasis,
    InvalidModulus,
    SourceModulusTooLarge,
    NonCoprimeCombinedBasis,
    LimbCountMismatch,
    PolynomialDimensionMismatch,
    NonCanonicalResidue,
    InvalidPlaintextModulus,
    DimensionOverflow,
    InsufficientTensorLiftRange,
    InsufficientScaleRange,
    CoefficientOutsideTensorBound,
    ScaleResultOutsideCenteredP,
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn validate_basis(q: &[u64], p: &[u64]) -> Result<(), BfvScaleRoundError> {
    if q.is_empty() || p.is_empty() {
        return Err(BfvScaleRoundError::EmptyBasis);
    }
    if q.iter().chain(p).any(|&m| m < 2) {
        return Err(BfvScaleRoundError::InvalidModulus);
    }
    // The extended-Euclid inverse routine uses signed i128 coefficients.
    // Restrict every Q and P modulus to i64::MAX so its intermediate
    // quotient/remainder and coefficient arithmetic remain within range.
    if q.iter().chain(p).any(|&m| m > i64::MAX as u64) {
        return Err(BfvScaleRoundError::SourceModulusTooLarge);
    }
    let all: Vec<u64> = q.iter().chain(p).copied().collect();
    for i in 0..all.len() {
        for j in (i + 1)..all.len() {
            if gcd(all[i], all[j]) != 1 {
                return Err(BfvScaleRoundError::NonCoprimeCombinedBasis);
            }
        }
    }
    Ok(())
}

fn inverse_mod(a: u64, modulus: u64) -> Option<u64> {
    let (mut old_r, mut r) = (a as i128, modulus as i128);
    let (mut old_s, mut s) = (1i128, 0i128);
    while r != 0 {
        let quotient = old_r / r;
        (old_r, r) = (r, old_r - quotient * r);
        (old_s, s) = (s, old_s - quotient * s);
    }
    if old_r != 1 {
        return None;
    }
    Some(old_s.rem_euclid(modulus as i128) as u64)
}

fn mul_mod(a: u64, b: u64, modulus: u64) -> u64 {
    ((a as u128 * b as u128) % modulus as u128) as u64
}

fn sub_mod(a: u64, b: u64, modulus: u64) -> u64 {
    ((a as u128 + modulus as u128 - b as u128) % modulus as u128) as u64
}

/// Garner-reconstruct the centered representative from a pairwise-coprime
/// combined basis. Returns (is_negative, absolute_magnitude).
fn reconstruct_centered(
    residues: &[u64],
    moduli: &[u64],
) -> Result<(bool, BigUint32), BfvScaleRoundError> {
    if residues.len() != moduli.len() {
        return Err(BfvScaleRoundError::LimbCountMismatch);
    }
    let mut canonical = BigUint32::zero();
    let mut product = BigUint32::from_u64(1);

    for (&residue, &modulus) in residues.iter().zip(moduli) {
        if residue >= modulus {
            return Err(BfvScaleRoundError::NonCanonicalResidue);
        }
        let x_mod = canonical.rem_u64(modulus).expect("positive modulus");
        let product_mod = product.rem_u64(modulus).expect("positive modulus");
        let inverse =
            inverse_mod(product_mod, modulus).ok_or(BfvScaleRoundError::NonCoprimeCombinedBasis)?;
        let digit = mul_mod(sub_mod(residue, x_mod, modulus), inverse, modulus);
        let mut term = product.clone();
        term.mul_u64_assign(digit);
        canonical.add_assign(&term);
        product.mul_u64_assign(modulus);
    }

    // Center in [-floor(M/2), ceil(M/2)-1]. For even M, M/2 maps to -M/2.
    let mut threshold = product.clone();
    threshold
        .sub_assign(&BigUint32::from_u64(1))
        .expect("positive product");
    threshold.div2_assign();
    if canonical.cmp_mag(&threshold) == Ordering::Greater {
        let mut magnitude = product;
        magnitude
            .sub_assign(&canonical)
            .expect("canonical value is below product");
        Ok((true, magnitude))
    } else {
        Ok((false, canonical))
    }
}

fn encode_signed_magnitude(negative: bool, magnitude: &BigUint32, modulus: u64) -> u64 {
    let residue = magnitude.rem_u64(modulus).expect("positive modulus");
    if negative && residue != 0 {
        modulus - residue
    } else {
        residue
    }
}

/// Apply exact BFV coefficient scale-and-round to one tensor component.
///
/// Each input is limb-major: [basis_limb][coefficient]. Q and P arrays must
/// contain residues of the same unreduced integer tensor coefficients.
/// The caller must supply a tensor formed from centered Q-basis ciphertext
/// components, with matching Q- and P-basis residues for each integer tensor
/// coefficient. The function cannot independently verify this cross-basis
/// consistency; it is a caller precondition.
///
/// The sufficient condition P > N*Q guarantees unique centered reconstruction
/// of tensor coefficients from QP under the bound |d| <= N*Q^2/2.
/// The additional condition P > t*N*Q + 1 guarantees that the rounded result
/// lies in the centered P interval. This second condition implies the first
/// for t >= 2, but is an extended-basis range contract, not a mathematical
/// requirement for computing the final residues directly modulo Q.
///
/// The function reconstructs d exactly from QP, rounds t*d/Q to nearest
/// (ties toward positive infinity), and returns the result modulo each Q limb.
///
/// This is a deliberately slow arbitrary-precision reference, not the
/// production RNS scale-and-round algorithm.
pub fn exact_bfv_scale_round_component(
    q_component: &[Vec<u64>],
    p_component: &[Vec<u64>],
    q_moduli: &[u64],
    p_moduli: &[u64],
    plaintext_modulus: u64,
    ring_dimension: usize,
) -> Result<Vec<Vec<u64>>, BfvScaleRoundError> {
    validate_basis(q_moduli, p_moduli)?;
    if plaintext_modulus < 2 {
        return Err(BfvScaleRoundError::InvalidPlaintextModulus);
    }
    if q_component.len() != q_moduli.len() || p_component.len() != p_moduli.len() {
        return Err(BfvScaleRoundError::LimbCountMismatch);
    }
    if ring_dimension == 0 {
        return Err(BfvScaleRoundError::PolynomialDimensionMismatch);
    }
    let n = u64::try_from(ring_dimension).map_err(|_| BfvScaleRoundError::DimensionOverflow)?;
    for limb in q_component.iter().chain(p_component.iter()) {
        if limb.len() != ring_dimension {
            return Err(BfvScaleRoundError::PolynomialDimensionMismatch);
        }
    }

    let q_product = BigUint32::product_u64(q_moduli).expect("validated positive Q moduli");
    let p_product = BigUint32::product_u64(p_moduli).expect("validated positive P moduli");

    let mut n_q = q_product.clone();
    n_q.mul_u64_assign(n);
    if p_product.cmp_mag(&n_q) != Ordering::Greater {
        return Err(BfvScaleRoundError::InsufficientTensorLiftRange);
    }

    let scale_factor = plaintext_modulus
        .checked_mul(n)
        .ok_or(BfvScaleRoundError::DimensionOverflow)?;
    let mut required_p = q_product.clone();
    required_p.mul_u64_assign(scale_factor);
    required_p.add_assign(&BigUint32::from_u64(1));
    if p_product.cmp_mag(&required_p) != Ordering::Greater {
        return Err(BfvScaleRoundError::InsufficientScaleRange);
    }

    // Conservative universal coefficient bound for d0, d1 and d2.
    let mut tensor_bound = q_product.mul(&q_product);
    tensor_bound.mul_u64_assign(n);
    tensor_bound.div2_assign();

    let mut combined_moduli = Vec::with_capacity(q_moduli.len() + p_moduli.len());
    combined_moduli.extend_from_slice(q_moduli);
    combined_moduli.extend_from_slice(p_moduli);

    let mut output = vec![vec![0u64; ring_dimension]; q_moduli.len()];
    for coefficient_index in 0..ring_dimension {
        let mut residues = Vec::with_capacity(combined_moduli.len());
        residues.extend(q_component.iter().map(|limb| limb[coefficient_index]));
        residues.extend(p_component.iter().map(|limb| limb[coefficient_index]));

        let (negative, magnitude) = reconstruct_centered(&residues, &combined_moduli)?;
        if magnitude.cmp_mag(&tensor_bound) == Ordering::Greater {
            return Err(BfvScaleRoundError::CoefficientOutsideTensorBound);
        }

        let mut numerator = magnitude.clone();
        numerator.mul_u64_assign(plaintext_modulus);
        let (mut quotient, remainder) = numerator.div_rem(&q_product).expect("Q is positive");

        // Round x=t*d/Q as floor(x+1/2). Positive ties increment; negative ties do not.
        // This rule satisfies R(x+n)=R(x)+n for every integer n.
        let mut twice_remainder = remainder;
        twice_remainder.mul_u64_assign(2);
        let comparison = twice_remainder.cmp_mag(&q_product);
        if (!negative && comparison != Ordering::Less)
            || (negative && comparison == Ordering::Greater)
        {
            quotient.add_assign(&BigUint32::from_u64(1));
        }

        // Ensure the signed rounded result has a unique centered P lift.
        let mut twice_quotient = quotient.clone();
        twice_quotient.mul_u64_assign(2);
        if twice_quotient.cmp_mag(&p_product) != Ordering::Less {
            return Err(BfvScaleRoundError::ScaleResultOutsideCenteredP);
        }

        for (limb_index, &modulus) in q_moduli.iter().enumerate() {
            output[limb_index][coefficient_index] =
                encode_signed_magnitude(negative, &quotient, modulus);
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::{exact_bfv_scale_round_component, BfvScaleRoundError};

    fn encode(values: &[i128], basis: &[u64]) -> Vec<Vec<u64>> {
        basis
            .iter()
            .map(|&m| {
                values
                    .iter()
                    .map(|&x| x.rem_euclid(m as i128) as u64)
                    .collect()
            })
            .collect()
    }

    fn expected(values: &[i128], q: u64, t: u64) -> Vec<i128> {
        values
            .iter()
            .map(|&x| {
                let numerator = x * t as i128;
                let divisor = q as i128;
                let floor = numerator.div_euclid(divisor);
                let remainder = numerator.rem_euclid(divisor);
                floor + if 2 * remainder >= divisor { 1 } else { 0 }
            })
            .collect()
    }

    fn assert_q_residues(actual: &[Vec<u64>], values: &[i128], q: &[u64], t: u64) {
        let q_product: u64 = q.iter().product();
        let want = expected(values, q_product, t);
        for (limb_index, &modulus) in q.iter().enumerate() {
            let residues: Vec<u64> = want
                .iter()
                .map(|&x| x.rem_euclid(modulus as i128) as u64)
                .collect();
            assert_eq!(actual[limb_index], residues);
        }
    }

    #[test]
    fn exact_scale_round_matches_signed_integer_oracle() {
        let q = [5, 7];
        let p = [13, 17];
        let d = [-122, -35];
        let got = exact_bfv_scale_round_component(&encode(&d, &q), &encode(&d, &p), &q, &p, 3, 2)
            .unwrap();
        assert_q_residues(&got, &d, &q, 3);
    }

    #[test]
    fn half_ties_round_toward_positive_infinity() {
        let q = [2, 7];
        let p = [3, 5, 11, 13];
        let d = [-3, -1, 1, 3];
        let got = exact_bfv_scale_round_component(&encode(&d, &q), &encode(&d, &p), &q, &p, 7, 4)
            .unwrap();
        assert_q_residues(&got, &d, &q, 7);
        // floor(x+1/2): [-1.5, -0.5, 0.5, 1.5] -> [-1, 0, 1, 2].
        let expected = [-1i128, 0, 1, 2];
        for (limb_index, &modulus) in q.iter().enumerate() {
            let residues: Vec<u64> = expected
                .iter()
                .map(|&x| x.rem_euclid(modulus as i128) as u64)
                .collect();
            assert_eq!(got[limb_index], residues);
        }
    }

    #[test]
    fn rejects_insufficient_tensor_lift_range_at_lower_boundary() {
        // Q=35, N=2, so N*Q=70. P=69 is coprime to Q and
        // is the largest integer immediately below the strict threshold.
        let q = [5, 7];
        let p = [3, 23];
        let d = [0, 0];

        assert_eq!(
            exact_bfv_scale_round_component(&encode(&d, &q), &encode(&d, &p), &q, &p, 2, 2,),
            Err(BfvScaleRoundError::InsufficientTensorLiftRange)
        );
    }

    #[test]
    fn rejects_scale_range_at_exact_strict_boundary() {
        // Q=35, N=2, t=2: t*N*Q+1=141 exactly.
        // P=3*47=141; the required inequality is strict.
        let q = [5, 7];
        let p = [3, 47];
        let d = [0, 0];

        assert_eq!(
            exact_bfv_scale_round_component(&encode(&d, &q), &encode(&d, &p), &q, &p, 2, 2,),
            Err(BfvScaleRoundError::InsufficientScaleRange)
        );
    }

    #[test]
    fn rejects_insufficient_scale_range() {
        let q = [5, 7];
        let p = [13, 17];
        let d = [1, 0];
        assert_eq!(
            exact_bfv_scale_round_component(&encode(&d, &q), &encode(&d, &p), &q, &p, 4, 2),
            Err(BfvScaleRoundError::InsufficientScaleRange)
        );
    }

    #[test]
    fn rejects_noncanonical_residue() {
        let q = [5, 7];
        let p = [13, 17];
        let d = [1, 0];
        let mut q_residues = encode(&d, &q);
        q_residues[0][0] = 5;
        assert_eq!(
            exact_bfv_scale_round_component(&q_residues, &encode(&d, &p), &q, &p, 3, 2),
            Err(BfvScaleRoundError::NonCanonicalResidue)
        );
    }

    #[test]
    fn rejects_coefficient_outside_tensor_bound() {
        let q = [5, 7];
        let p = [13, 17];
        let d = [1300, 0];
        assert_eq!(
            exact_bfv_scale_round_component(&encode(&d, &q), &encode(&d, &p), &q, &p, 3, 2),
            Err(BfvScaleRoundError::CoefficientOutsideTensorBound)
        );
    }

    #[test]
    fn rejects_non_coprime_combined_basis() {
        let q = [5, 7];
        let p = [13, 5];
        let d = [1, 0];
        assert_eq!(
            exact_bfv_scale_round_component(&encode(&d, &q), &encode(&d, &p), &q, &p, 3, 2),
            Err(BfvScaleRoundError::NonCoprimeCombinedBasis)
        );
    }

    #[test]
    fn rounding_is_equivariant_under_integer_translations() {
        // Q=10, P=231, N=2, t=3. The values +/-5 are exact half ties.
        let q = [2, 5];
        let p = [3, 7, 11];
        let base = [-5i128, 5];
        let shift = 10i128; // A Q-lift shift changes t*d/Q by exactly t=3.
        let shifted: Vec<i128> = base.iter().map(|&x| x + shift).collect();
        let base_out =
            exact_bfv_scale_round_component(&encode(&base, &q), &encode(&base, &p), &q, &p, 3, 2)
                .unwrap();
        let shifted_out = exact_bfv_scale_round_component(
            &encode(&shifted, &q),
            &encode(&shifted, &p),
            &q,
            &p,
            3,
            2,
        )
        .unwrap();
        // floor(-1.5+0.5)=-1 and floor(1.5+0.5)=2.
        let expected_base = [-1i128, 2];
        for (limb_index, &modulus) in q.iter().enumerate() {
            let base_residues: Vec<u64> = expected_base
                .iter()
                .map(|&x| x.rem_euclid(modulus as i128) as u64)
                .collect();
            assert_eq!(base_out[limb_index], base_residues);
            for i in 0..base.len() {
                let expected_shifted = (base_out[limb_index][i] as u128 + 3u128) % modulus as u128;
                assert_eq!(shifted_out[limb_index][i], expected_shifted as u64);
            }
        }
    }
}
