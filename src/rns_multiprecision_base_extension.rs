//! Exact multi-precision centered RNS base extension for doctoral Paper 1.
//!
//! Uses BigUint32 as an arbitrary-width reference accumulator. This is a
//! correctness implementation, not constant-time or production crypto code.

use crate::big_uint32::BigUint32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MultiPrecisionBaseExtensionError {
    EmptySourceBasis,
    InvalidModulus,
    SourceModulusTooLarge,
    NonCoprimeSourceBasis,
    WrongResidueCount,
    NonCanonicalResidue,
    InverseDoesNotExist,
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn validate_source_basis(source: &[u64]) -> Result<(), MultiPrecisionBaseExtensionError> {
    if source.is_empty() {
        return Err(MultiPrecisionBaseExtensionError::EmptySourceBasis);
    }
    if source.iter().any(|&q| q < 2) {
        return Err(MultiPrecisionBaseExtensionError::InvalidModulus);
    }
    // The extended-Euclid implementation below uses signed i128 coefficients.
    // Restricting q to i64::MAX keeps its intermediate coefficient products safe.
    if source.iter().any(|&q| q > i64::MAX as u64) {
        return Err(MultiPrecisionBaseExtensionError::SourceModulusTooLarge);
    }
    for i in 0..source.len() {
        for j in (i + 1)..source.len() {
            if gcd(source[i], source[j]) != 1 {
                return Err(MultiPrecisionBaseExtensionError::NonCoprimeSourceBasis);
            }
        }
    }
    Ok(())
}

fn inverse_mod(a: u64, modulus: u64) -> Result<u64, MultiPrecisionBaseExtensionError> {
    let (mut old_r, mut r) = (a as i128, modulus as i128);
    let (mut old_s, mut s) = (1i128, 0i128);

    while r != 0 {
        let quotient = old_r / r;
        (old_r, r) = (r, old_r - quotient * r);
        (old_s, s) = (s, old_s - quotient * s);
    }

    if old_r != 1 {
        return Err(MultiPrecisionBaseExtensionError::InverseDoesNotExist);
    }
    Ok(old_s.rem_euclid(modulus as i128) as u64)
}

fn mul_mod(a: u64, b: u64, modulus: u64) -> u64 {
    ((a as u128 * b as u128) % modulus as u128) as u64
}

fn sub_mod(a: u64, b: u64, modulus: u64) -> u64 {
    ((a as u128 + modulus as u128 - b as u128) % modulus as u128) as u64
}

/// Reconstruct the unique canonical source integer, center it in
/// [-floor(Q/2), ceil(Q/2)-1], then return its residues in each target modulus.
///
/// Source moduli must be pairwise coprime. Target moduli need only be >= 2;
/// they are not required to be coprime to source or to one another.
pub fn exact_centered_base_extend_multiprecision(
    residues: &[u64],
    source: &[u64],
    target: &[u64],
) -> Result<Vec<u64>, MultiPrecisionBaseExtensionError> {
    validate_source_basis(source)?;

    if residues.len() != source.len() {
        return Err(MultiPrecisionBaseExtensionError::WrongResidueCount);
    }
    if residues.iter().zip(source).any(|(&r, &q)| r >= q) {
        return Err(MultiPrecisionBaseExtensionError::NonCanonicalResidue);
    }
    if target.iter().any(|&p| p < 2) {
        return Err(MultiPrecisionBaseExtensionError::InvalidModulus);
    }

    // Incremental Garner reconstruction:
    // x is the exact partial reconstruction and prefix is q_0 ... q_(i-1).
    // At stage i, d_i = (r_i - x) * prefix^(-1) mod q_i.
    let mut x = BigUint32::zero();
    let mut prefix = BigUint32::from_u64(1);

    for (&residue, &qi) in residues.iter().zip(source) {
        let x_mod = x.rem_u64(qi).expect("validated nonzero source modulus");
        let prefix_mod = prefix
            .rem_u64(qi)
            .expect("validated nonzero source modulus");
        let inverse = inverse_mod(prefix_mod, qi)?;
        let delta = sub_mod(residue, x_mod, qi);
        let digit = mul_mod(delta, inverse, qi);

        let mut term = prefix.clone();
        term.mul_u64_assign(digit);
        x.add_assign(&term);
        prefix.mul_u64_assign(qi);
    }

    // prefix is now Q. The centered representative is negative exactly
    // when canonical x > floor((Q - 1)/2); this maps even-Q midpoint to -Q/2.
    let mut threshold = prefix.clone();
    threshold
        .sub_assign(&BigUint32::from_u64(1))
        .expect("Q is positive");
    threshold.div2_assign();
    let is_negative = x.cmp_mag(&threshold) == core::cmp::Ordering::Greater;

    let mut output = Vec::with_capacity(target.len());
    for &p in target {
        let x_mod = x.rem_u64(p).expect("validated nonzero target modulus");
        if is_negative {
            let q_mod = prefix.rem_u64(p).expect("validated nonzero target modulus");
            output.push(sub_mod(x_mod, q_mod, p));
        } else {
            output.push(x_mod);
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::{
        exact_centered_base_extend_multiprecision, MultiPrecisionBaseExtensionError as Error,
    };
    use crate::big_uint32::BigUint32;

    fn encode_signed(x: i128, basis: &[u64]) -> Vec<u64> {
        basis
            .iter()
            .map(|&q| x.rem_euclid(q as i128) as u64)
            .collect()
    }

    #[test]
    fn exhaustive_small_centered_interval_matches_integer_oracle() {
        let source = [5, 7, 13];
        let target = [17, 19];
        let q = 5i128 * 7 * 13;
        for x in -(q / 2)..=(q / 2) {
            let got = exact_centered_base_extend_multiprecision(
                &encode_signed(x, &source),
                &source,
                &target,
            )
            .unwrap();
            assert_eq!(got, encode_signed(x, &target), "x={x}");
        }
    }

    #[test]
    fn even_product_midpoint_maps_to_negative_half() {
        let source = [2, 3, 5];
        let target = [7, 11];
        let got = exact_centered_base_extend_multiprecision(&[1, 0, 0], &source, &target).unwrap();
        assert_eq!(got, encode_signed(-15, &target));
    }

    #[test]
    fn product_over_128_bits_and_negative_centered_value() {
        let source = [
            2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83,
            89, 97, 101, 103, 107, 109, 113,
        ];
        let target = [101, 103, 107];
        let mut q = BigUint32::product_u64(&source).unwrap();
        assert!(q.limbs().len() > 4);

        q.sub_assign(&BigUint32::from_u64(123)).unwrap();
        let residues: Vec<u64> = source.iter().map(|&m| q.rem_u64(m).unwrap()).collect();
        let got = exact_centered_base_extend_multiprecision(&residues, &source, &target).unwrap();
        let expected: Vec<u64> = target
            .iter()
            .map(|&m| (-123i128).rem_euclid(m as i128) as u64)
            .collect();
        assert_eq!(got, expected);
    }

    #[test]
    fn large_basis_matches_independent_crt_golden_vectors() {
        // Golden vectors generated independently with the Python arbitrary-
        // precision CRT oracle (tools/reference/rns_crt_oracle.py).
        // The source product is 155 bits; targets are [127, 131, 137].
        let source = [
            2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83,
            89, 97, 101, 103, 107, 109, 113,
        ];
        let target = [127, 131, 137];
        let cases: [([u64; 30], [u64; 3]); 4] = [
            (
                [
                    1, 2, 4, 6, 10, 12, 16, 18, 22, 28, 30, 36, 40, 42, 46, 52, 58, 60, 66, 70, 72,
                    78, 82, 88, 96, 100, 102, 106, 108, 112,
                ],
                [126, 130, 136],
            ),
            (
                [
                    1, 0, 4, 1, 9, 1, 15, 4, 12, 20, 2, 36, 32, 3, 2, 28, 24, 15, 39, 28, 0, 48,
                    61, 5, 61, 0, 24, 33, 47, 93,
                ],
                [64, 73, 0],
            ),
            (
                [
                    1, 0, 4, 4, 2, 9, 0, 17, 5, 3, 6, 36, 36, 5, 29, 39, 57, 3, 46, 21, 0, 75, 12,
                    12, 65, 0, 67, 86, 94, 11,
                ],
                [78, 16, 0],
            ),
            (
                [
                    1, 2, 1, 1, 1, 12, 11, 2, 7, 21, 3, 34, 33, 41, 2, 28, 45, 48, 10, 11, 42, 27,
                    49, 67, 13, 37, 52, 17, 48, 24,
                ],
                [102, 112, 129],
            ),
        ];

        for (residues, expected) in cases {
            let actual =
                exact_centered_base_extend_multiprecision(&residues, &source, &target).unwrap();
            assert_eq!(actual.as_slice(), &expected);
        }
    }

    #[test]
    fn deterministic_boundary_and_random_vectors_match_integer_oracle() {
        // Fixed vectors generated from signed integers with an independent
        // arbitrary-precision integer oracle. Q is 155 bits and even.
        let source = [
            2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83,
            89, 97, 101, 103, 107, 109, 113,
        ];
        let target = [127, 131, 137];
        let cases: [([u64; 30], [u64; 3]); 12] = [
            (
                [
                    1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                    0, 0, 0, 0,
                ],
                [59, 72, 71],
            ),
            (
                [
                    0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                    1, 1, 1, 1,
                ],
                [60, 73, 72],
            ),
            (
                [
                    0, 0, 3, 4, 2, 6, 4, 9, 8, 7, 30, 12, 0, 37, 29, 17, 5, 1, 56, 52, 50, 44, 40,
                    34, 26, 22, 20, 16, 14, 10,
                ],
                [55, 64, 57],
            ),
            (
                [
                    1, 0, 2, 3, 9, 7, 13, 10, 15, 22, 1, 25, 0, 6, 18, 36, 54, 60, 11, 19, 23, 35,
                    43, 55, 71, 79, 83, 91, 95, 103,
                ],
                [4, 8, 14],
            ),
            (
                [
                    1, 2, 4, 6, 10, 12, 16, 18, 22, 28, 30, 36, 40, 42, 46, 52, 58, 60, 66, 70, 72,
                    78, 82, 88, 96, 100, 102, 106, 108, 112,
                ],
                [126, 130, 136],
            ),
            (
                [
                    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                    1, 1, 1, 1,
                ],
                [1, 1, 1],
            ),
            (
                [
                    1, 0, 3, 4, 2, 6, 4, 9, 8, 7, 30, 12, 0, 37, 29, 17, 5, 1, 56, 52, 50, 44, 40,
                    34, 26, 22, 20, 16, 14, 10,
                ],
                [123, 123, 123],
            ),
            (
                [
                    0, 0, 2, 3, 9, 7, 13, 10, 15, 22, 1, 25, 0, 6, 18, 36, 54, 60, 11, 19, 23, 35,
                    43, 55, 71, 79, 83, 91, 95, 103,
                ],
                [72, 67, 80],
            ),
            (
                [
                    1, 1, 3, 5, 9, 11, 15, 17, 21, 27, 29, 35, 39, 41, 45, 51, 57, 59, 65, 69, 71,
                    77, 81, 87, 95, 99, 101, 105, 107, 111,
                ],
                [66, 57, 64],
            ),
            (
                [
                    0, 0, 3, 4, 5, 9, 4, 4, 11, 24, 25, 16, 8, 37, 4, 19, 13, 4, 22, 4, 4, 50, 44,
                    23, 96, 86, 88, 28, 10, 77,
                ],
                [93, 29, 114],
            ),
            (
                [
                    1, 1, 0, 5, 10, 12, 12, 10, 2, 2, 17, 0, 31, 13, 45, 31, 3, 13, 13, 1, 59, 57,
                    21, 17, 71, 71, 89, 48, 103, 79,
                ],
                [91, 3, 68],
            ),
            (
                [
                    0, 1, 4, 5, 1, 10, 8, 4, 13, 26, 19, 23, 38, 20, 46, 38, 6, 13, 6, 45, 26, 34,
                    45, 12, 7, 49, 17, 18, 24, 70,
                ],
                [63, 57, 65],
            ),
        ];

        for (residues, expected) in cases {
            let actual =
                exact_centered_base_extend_multiprecision(&residues, &source, &target).unwrap();
            assert_eq!(actual.as_slice(), &expected);
        }
    }

    #[test]
    fn target_may_share_factor_with_source() {
        let source = [5, 7];
        let target = [5, 11];
        let got = exact_centered_base_extend_multiprecision(&[2, 5], &source, &target).unwrap();
        assert_eq!(got, vec![2, 1]); // x = 12
    }

    #[test]
    fn rejects_non_coprime_source_basis() {
        assert_eq!(
            exact_centered_base_extend_multiprecision(&[1, 2], &[6, 9], &[11]),
            Err(Error::NonCoprimeSourceBasis)
        );
    }

    #[test]
    fn rejects_noncanonical_residue() {
        assert_eq!(
            exact_centered_base_extend_multiprecision(&[5, 0], &[5, 7], &[11]),
            Err(Error::NonCanonicalResidue)
        );
    }

    #[test]
    fn rejects_wrong_residue_count() {
        assert_eq!(
            exact_centered_base_extend_multiprecision(&[1], &[5, 7], &[11]),
            Err(Error::WrongResidueCount)
        );
    }

    #[test]
    fn rejects_invalid_target_modulus() {
        assert_eq!(
            exact_centered_base_extend_multiprecision(&[1, 2], &[5, 7], &[1]),
            Err(Error::InvalidModulus)
        );
    }

    #[test]
    fn source_and_target_moduli_near_integer_limits_are_exact() {
        let source = [2u64, i64::MAX as u64];
        let target = [u64::MAX, u64::MAX - 2];
        let value = -(i64::MAX as i128);

        let residues = encode_signed(value, &source);
        let actual =
            exact_centered_base_extend_multiprecision(&residues, &source, &target).unwrap();

        assert_eq!(actual, encode_signed(value, &target));
    }

    #[test]
    fn large_target_basis_may_share_factors_with_source() {
        let source = [2u64, i64::MAX as u64];
        let target = [2u64, i64::MAX as u64, u64::MAX];

        for value in [-(i64::MAX as i128), i64::MAX as i128 - 1] {
            let residues = encode_signed(value, &source);
            let actual =
                exact_centered_base_extend_multiprecision(&residues, &source, &target).unwrap();

            assert_eq!(actual, encode_signed(value, &target), "value={value}");
        }
    }
}
