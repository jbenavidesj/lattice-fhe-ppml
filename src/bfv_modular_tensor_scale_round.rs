//! Exact BFV modular tensor scale-and-round reference for Paper 1.
//!
//! Unlike the QP integer-lift oracle, this operator first interprets each
//! tensor coefficient in R_Q, selects its centered CRT representative, and
//! then computes round(t*d_hat/Q). It is a reference operator, not by itself
//! a proof of BFV multiplication correctness or a production implementation.

use crate::big_uint32::BigUint32;
use core::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModularTensorScaleRoundError {
    EmptyBasis,
    InvalidModulus,
    ModulusTooLarge,
    NonCoprimeBasis,
    LimbCountMismatch,
    PolynomialDimensionMismatch,
    NonCanonicalResidue,
    InvalidPlaintextModulus,
    DimensionOverflow,
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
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

/// Reconstruct the unique centered representative from pairwise-coprime Q limbs.
fn reconstruct_centered(
    residues: &[u64],
    moduli: &[u64],
) -> Result<(bool, BigUint32), ModularTensorScaleRoundError> {
    if residues.len() != moduli.len() {
        return Err(ModularTensorScaleRoundError::LimbCountMismatch);
    }

    let mut canonical = BigUint32::zero();
    let mut product = BigUint32::from_u64(1);

    for (&residue, &modulus) in residues.iter().zip(moduli) {
        if residue >= modulus {
            return Err(ModularTensorScaleRoundError::NonCanonicalResidue);
        }
        let x_mod = canonical.rem_u64(modulus).expect("positive modulus");
        let product_mod = product.rem_u64(modulus).expect("positive modulus");
        let inverse = inverse_mod(product_mod, modulus)
            .ok_or(ModularTensorScaleRoundError::NonCoprimeBasis)?;
        let digit = mul_mod(sub_mod(residue, x_mod, modulus), inverse, modulus);
        let mut term = product.clone();
        term.mul_u64_assign(digit);
        canonical.add_assign(&term);
        product.mul_u64_assign(modulus);
    }

    // Center in [-floor(Q/2), ceil(Q/2)-1]; Q/2 maps negative for even Q.
    let mut threshold = product.clone();
    threshold
        .sub_assign(&BigUint32::from_u64(1))
        .expect("Q is positive");
    threshold.div2_assign();

    if canonical.cmp_mag(&threshold) == Ordering::Greater {
        let mut magnitude = product;
        magnitude.sub_assign(&canonical).expect("canonical < Q");
        Ok((true, magnitude))
    } else {
        Ok((false, canonical))
    }
}

fn encode_signed(negative: bool, magnitude: &BigUint32, modulus: u64) -> u64 {
    let residue = magnitude.rem_u64(modulus).expect("positive modulus");
    if negative && residue != 0 {
        modulus - residue
    } else {
        residue
    }
}

/// Scale each coefficient of d0, d1, and d2 from its centered representative
/// in R_Q. Input and output shape is [component][Q limb][coefficient].
///
/// Rounding is R(x)=floor(x+1/2), so exact ties go toward positive infinity.
pub fn exact_bfv_modular_tensor_scale_round(
    tensor_q: &[Vec<Vec<u64>>; 3],
    q_moduli: &[u64],
    plaintext_modulus: u64,
) -> Result<[Vec<Vec<u64>>; 3], ModularTensorScaleRoundError> {
    if q_moduli.is_empty() {
        return Err(ModularTensorScaleRoundError::EmptyBasis);
    }
    if q_moduli.iter().any(|&q| q < 2) {
        return Err(ModularTensorScaleRoundError::InvalidModulus);
    }
    if q_moduli.iter().any(|&q| q > i64::MAX as u64) {
        return Err(ModularTensorScaleRoundError::ModulusTooLarge);
    }
    for i in 0..q_moduli.len() {
        for j in (i + 1)..q_moduli.len() {
            if gcd(q_moduli[i], q_moduli[j]) != 1 {
                return Err(ModularTensorScaleRoundError::NonCoprimeBasis);
            }
        }
    }
    if plaintext_modulus < 2 {
        return Err(ModularTensorScaleRoundError::InvalidPlaintextModulus);
    }

    let ring_dimension = tensor_q[0]
        .first()
        .map(|limb| limb.len())
        .ok_or(ModularTensorScaleRoundError::PolynomialDimensionMismatch)?;
    if ring_dimension == 0 {
        return Err(ModularTensorScaleRoundError::PolynomialDimensionMismatch);
    }
    u64::try_from(ring_dimension).map_err(|_| ModularTensorScaleRoundError::DimensionOverflow)?;

    for component in tensor_q {
        if component.len() != q_moduli.len() {
            return Err(ModularTensorScaleRoundError::LimbCountMismatch);
        }
        if component.iter().any(|limb| limb.len() != ring_dimension) {
            return Err(ModularTensorScaleRoundError::PolynomialDimensionMismatch);
        }
        for (limb, &modulus) in component.iter().zip(q_moduli) {
            if limb.iter().any(|&residue| residue >= modulus) {
                return Err(ModularTensorScaleRoundError::NonCanonicalResidue);
            }
        }
    }

    let q_product = BigUint32::product_u64(q_moduli).expect("validated positive Q moduli");
    let mut output: [Vec<Vec<u64>>; 3] =
        core::array::from_fn(|_| vec![vec![0u64; ring_dimension]; q_moduli.len()]);

    for component_index in 0..3 {
        for coefficient_index in 0..ring_dimension {
            let residues: Vec<u64> = tensor_q[component_index]
                .iter()
                .map(|limb| limb[coefficient_index])
                .collect();
            let (negative, magnitude) = reconstruct_centered(&residues, q_moduli)?;

            let mut numerator = magnitude.clone();
            numerator.mul_u64_assign(plaintext_modulus);
            let (mut quotient, remainder) = numerator.div_rem(&q_product).expect("Q is positive");

            // For -a/Q, ties must not increment the magnitude; for +a/Q,
            // ties do increment. This implements floor(x + 1/2).
            let mut twice_remainder = remainder;
            twice_remainder.mul_u64_assign(2);
            let comparison = twice_remainder.cmp_mag(&q_product);
            if (!negative && comparison != Ordering::Less)
                || (negative && comparison == Ordering::Greater)
            {
                quotient.add_assign(&BigUint32::from_u64(1));
            }

            for (limb_index, &modulus) in q_moduli.iter().enumerate() {
                output[component_index][limb_index][coefficient_index] =
                    encode_signed(negative, &quotient, modulus);
            }
        }
    }

    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::{exact_bfv_modular_tensor_scale_round, ModularTensorScaleRoundError};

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

    fn round_ties_positive(numerator: i128, denominator: i128) -> i128 {
        numerator.div_euclid(denominator)
            + i128::from(2 * numerator.rem_euclid(denominator) >= denominator)
    }

    #[test]
    fn scales_all_three_components_from_centered_modular_representatives() {
        let q = [5, 7];
        let values = [[-17i128, -5], [0, 5], [17, 30]];
        let tensor = [
            encode(&values[0], &q),
            encode(&values[1], &q),
            encode(&values[2], &q),
        ];
        let got = exact_bfv_modular_tensor_scale_round(&tensor, &q, 3).unwrap();
        let q_product = 35i128;

        for c in 0..3 {
            let expected: Vec<u64> = values[c]
                .iter()
                .map(|&x| {
                    let centered = x.rem_euclid(q_product);
                    let centered = if centered > q_product / 2 {
                        centered - q_product
                    } else {
                        centered
                    };
                    round_ties_positive(3 * centered, q_product).rem_euclid(q_product) as u64
                })
                .collect();
            for (limb_index, &modulus) in q.iter().enumerate() {
                let residues: Vec<u64> = expected.iter().map(|&x| x % modulus).collect();
                assert_eq!(got[c][limb_index], residues);
            }
        }
    }

    #[test]
    fn modular_and_integer_lift_oracles_can_differ() {
        // Q=35, t=3, unreduced integer D=100.
        // The QP integer-lift route rounds 300/35 to 9.
        // The modular route sees 30 mod 35, centers it to -5, and rounds -15/35 to 0.
        let q = [5, 7];
        let tensor = [encode(&[30], &q), encode(&[0], &q), encode(&[0], &q)];
        let got = exact_bfv_modular_tensor_scale_round(&tensor, &q, 3).unwrap();
        assert_eq!(got[0][0][0], 0);
        assert_eq!(got[0][1][0], 0);
    }

    #[test]
    fn half_ties_round_toward_positive_infinity() {
        let q = [2, 7]; // Q=14, t=7
        let values = [-3i128, -1, 1, 3];
        let tensor = [
            encode(&values, &q),
            encode(&[0, 0, 0, 0], &q),
            encode(&[0, 0, 0, 0], &q),
        ];
        let got = exact_bfv_modular_tensor_scale_round(&tensor, &q, 7).unwrap();
        // R(-1.5), R(-0.5), R(0.5), R(1.5) = -1, 0, 1, 2.
        let expected = [-1i128, 0, 1, 2];
        for (limb_index, &modulus) in q.iter().enumerate() {
            let residues: Vec<u64> = expected
                .iter()
                .map(|&x| x.rem_euclid(modulus as i128) as u64)
                .collect();
            assert_eq!(got[0][limb_index], residues);
        }
    }

    #[test]
    fn rejects_noncanonical_residue() {
        let q = [5, 7];
        let mut tensor = [encode(&[1], &q), encode(&[0], &q), encode(&[0], &q)];
        tensor[0][0][0] = 5;
        assert_eq!(
            exact_bfv_modular_tensor_scale_round(&tensor, &q, 3),
            Err(ModularTensorScaleRoundError::NonCanonicalResidue)
        );
    }

    #[test]
    fn rejects_non_coprime_basis() {
        let q = [5, 10];
        let tensor = [encode(&[1], &q), encode(&[0], &q), encode(&[0], &q)];
        assert_eq!(
            exact_bfv_modular_tensor_scale_round(&tensor, &q, 3),
            Err(ModularTensorScaleRoundError::NonCoprimeBasis)
        );
    }

    #[test]
    fn rejects_invalid_component_dimensions() {
        let q = [5, 7];
        let tensor = [encode(&[1], &q), encode(&[0, 0], &q), encode(&[0], &q)];
        assert_eq!(
            exact_bfv_modular_tensor_scale_round(&tensor, &q, 3),
            Err(ModularTensorScaleRoundError::PolynomialDimensionMismatch)
        );
    }
}
