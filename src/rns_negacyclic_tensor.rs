//! Exact modular negacyclic tensor product for the doctoral Paper 1 RNS reference path.
//!
//! For each RNS limb q, computes multiplication in
//! (Z/qZ)[X]/(X^N + 1). This is a correctness reference, not constant-time
//! and not a production NTT implementation.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NegacyclicTensorError {
    EmptyPolynomial,
    DimensionMismatch,
    InvalidModulus,
    NonCanonicalCoefficient,
}

/// Multiply two coefficient vectors in (Z/qZ)[X]/(X^N + 1).
///
/// Coefficients must be canonical residues in [0, q). The output has the
/// same dimension. Terms with degree >= N wrap around with a negative sign
/// because X^N = -1 in the negacyclic quotient ring.
pub fn negacyclic_tensor_product_mod(
    lhs: &[u64],
    rhs: &[u64],
    modulus: u64,
) -> Result<Vec<u64>, NegacyclicTensorError> {
    if lhs.is_empty() || rhs.is_empty() {
        return Err(NegacyclicTensorError::EmptyPolynomial);
    }
    if lhs.len() != rhs.len() {
        return Err(NegacyclicTensorError::DimensionMismatch);
    }
    if modulus < 2 {
        return Err(NegacyclicTensorError::InvalidModulus);
    }
    if lhs.iter().chain(rhs).any(|&x| x >= modulus) {
        return Err(NegacyclicTensorError::NonCanonicalCoefficient);
    }

    let n = lhs.len();
    let q = modulus as u128;
    let mut out = vec![0u64; n];

    for (i, &a) in lhs.iter().enumerate() {
        for (j, &b) in rhs.iter().enumerate() {
            let degree = i + j;
            let product = ((a as u128) * (b as u128)) % q;
            let term = if degree >= n && product != 0 {
                q - product
            } else {
                product
            };
            let k = degree % n;
            out[k] = ((out[k] as u128 + term) % q) as u64;
        }
    }
    Ok(out)
}

/// Compute the tensor product independently in every RNS modulus.
/// Each limb is represented by one canonical coefficient vector.
pub fn rns_negacyclic_tensor_product(
    lhs_limbs: &[Vec<u64>],
    rhs_limbs: &[Vec<u64>],
    moduli: &[u64],
) -> Result<Vec<Vec<u64>>, NegacyclicTensorError> {
    if moduli.is_empty() {
        return Err(NegacyclicTensorError::InvalidModulus);
    }
    if lhs_limbs.len() != moduli.len() || rhs_limbs.len() != moduli.len() {
        return Err(NegacyclicTensorError::DimensionMismatch);
    }

    let mut result = Vec::with_capacity(moduli.len());
    for i in 0..moduli.len() {
        result.push(negacyclic_tensor_product_mod(
            &lhs_limbs[i],
            &rhs_limbs[i],
            moduli[i],
        )?);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::{
        negacyclic_tensor_product_mod, rns_negacyclic_tensor_product,
        NegacyclicTensorError as Error,
    };

    #[test]
    fn degree_two_negacyclic_product_matches_hand_calculation() {
        // (1 + 2X)(3 + 4X) mod (X^2 + 1)
        // = (3 - 8) + (4 + 6)X = -5 + 10X.
        assert_eq!(
            negacyclic_tensor_product_mod(&[1, 2], &[3, 4], 17).unwrap(),
            vec![12, 10]
        );
    }

    #[test]
    fn degree_four_wraparound_uses_negative_sign() {
        // X^3 * X = X^4 = -1 in the quotient ring.
        assert_eq!(
            negacyclic_tensor_product_mod(&[0, 0, 0, 1], &[0, 1, 0, 0], 19).unwrap(),
            vec![18, 0, 0, 0]
        );
    }

    #[test]
    fn product_matches_schoolbook_integer_oracle() {
        let a = [3u64, 5, 2, 7];
        let b = [6u64, 1, 4, 3];
        let q = 17u64;
        let mut expected = [0i128; 4];
        for i in 0..4 {
            for j in 0..4 {
                let degree = i + j;
                let k = degree % 4;
                let sign = if degree >= 4 { -1 } else { 1 };
                expected[k] += sign * (a[i] as i128) * (b[j] as i128);
            }
        }
        let expected: Vec<u64> = expected
            .iter()
            .map(|&x| x.rem_euclid(q as i128) as u64)
            .collect();
        assert_eq!(negacyclic_tensor_product_mod(&a, &b, q).unwrap(), expected);
    }

    #[test]
    fn supports_moduli_near_u64_max_without_product_overflow() {
        let q = u64::MAX - 58;
        let a = [q - 1, q - 2];
        let b = [q - 3, q - 4];
        let got = negacyclic_tensor_product_mod(&a, &b, q).unwrap();
        let q128 = q as u128;
        let c0 = (((a[0] as u128 * b[0] as u128) % q128)
            + q128
            - ((a[1] as u128 * b[1] as u128) % q128)) % q128;
        let c1 = (((a[0] as u128 * b[1] as u128) % q128)
            + ((a[1] as u128 * b[0] as u128) % q128)) % q128;
        assert_eq!(got, vec![c0 as u64, c1 as u64]);
    }

    #[test]
    fn rns_product_runs_independently_on_each_limb() {
        let moduli = [17, 97];
        let lhs = vec![vec![1, 2], vec![1, 2]];
        let rhs = vec![vec![3, 4], vec![3, 4]];
        assert_eq!(
            rns_negacyclic_tensor_product(&lhs, &rhs, &moduli).unwrap(),
            vec![vec![12, 10], vec![92, 10]]
        );
    }

    #[test]
    fn rejects_empty_polynomial() {
        assert_eq!(
            negacyclic_tensor_product_mod(&[], &[], 17),
            Err(Error::EmptyPolynomial)
        );
    }

    #[test]
    fn rejects_dimension_mismatch() {
        assert_eq!(
            negacyclic_tensor_product_mod(&[1, 2], &[1], 17),
            Err(Error::DimensionMismatch)
        );
    }

    #[test]
    fn rejects_invalid_modulus_and_noncanonical_coefficients() {
        assert_eq!(
            negacyclic_tensor_product_mod(&[0], &[0], 1),
            Err(Error::InvalidModulus)
        );
        assert_eq!(
            negacyclic_tensor_product_mod(&[17], &[0], 17),
            Err(Error::NonCanonicalCoefficient)
        );
    }
}
