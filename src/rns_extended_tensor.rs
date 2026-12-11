//! Exact Q/P RNS tensor integration for doctoral thesis Paper 1.
//!
//! This is a correctness bridge: ciphertext-component coefficients are first
//! centered-lifted from Q to P, then each tensor component is multiplied
//! independently in Q and P. It is not an efficient BFV implementation.

use crate::rns_multiprecision_base_extension::{
    exact_centered_base_extend_multiprecision, MultiPrecisionBaseExtensionError,
};
use crate::rns_negacyclic_tensor::{rns_negacyclic_tensor_product, NegacyclicTensorError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtendedTensorError {
    EmptyBasis,
    InvalidModulus,
    NonCoprimeCombinedBasis,
    LimbCountMismatch,
    PolynomialDimensionMismatch,
    BaseExtension(MultiPrecisionBaseExtensionError),
    Tensor(NegacyclicTensorError),
}

/// Three components of a two-component ciphertext tensor product.
///
/// Each basis is organized as `[component][limb][coefficient]`.
/// When produced by `exact_qp_ciphertext_tensor_product`, the Q- and
/// P-basis residues for each component coefficient represent the same
/// unreduced integer tensor coefficient. Manually constructed values are
/// not guaranteed to satisfy this cross-basis consistency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TensorComponents {
    /// d0, d1, d2; each component is limb-major.
    pub q_basis: [Vec<Vec<u64>>; 3],
    /// d0, d1, d2; each component is limb-major.
    pub p_basis: [Vec<Vec<u64>>; 3],
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn validate_combined_basis(q: &[u64], p: &[u64]) -> Result<(), ExtendedTensorError> {
    if q.is_empty() || p.is_empty() {
        return Err(ExtendedTensorError::EmptyBasis);
    }
    if q.iter().chain(p).any(|&m| m < 2) {
        return Err(ExtendedTensorError::InvalidModulus);
    }
    let all: Vec<u64> = q.iter().chain(p).copied().collect();
    for i in 0..all.len() {
        for j in (i + 1)..all.len() {
            if gcd(all[i], all[j]) != 1 {
                return Err(ExtendedTensorError::NonCoprimeCombinedBasis);
            }
        }
    }
    Ok(())
}

fn validate_polynomial_set(
    polynomials: &[&[Vec<u64>]],
    q: &[u64],
) -> Result<usize, ExtendedTensorError> {
    for polynomial in polynomials {
        if polynomial.len() != q.len() {
            return Err(ExtendedTensorError::LimbCountMismatch);
        }
    }
    let n = polynomials
        .first()
        .and_then(|p| p.first())
        .map(|limb| limb.len())
        .filter(|&n| n > 0)
        .ok_or(ExtendedTensorError::PolynomialDimensionMismatch)?;

    for polynomial in polynomials {
        for limb in polynomial.iter() {
            if limb.len() != n {
                return Err(ExtendedTensorError::PolynomialDimensionMismatch);
            }
        }
    }
    Ok(n)
}

/// Centered-lift every coefficient of one Q-basis polynomial into P.
/// Input and output are both limb-major: [limb][coefficient].
fn extend_polynomial(
    polynomial_q: &[Vec<u64>],
    q: &[u64],
    p: &[u64],
) -> Result<Vec<Vec<u64>>, ExtendedTensorError> {
    let n = polynomial_q[0].len();
    let mut output = vec![vec![0u64; n]; p.len()];
    for coefficient_index in 0..n {
        let residues: Vec<u64> = polynomial_q
            .iter()
            .map(|limb| limb[coefficient_index])
            .collect();
        let extended = exact_centered_base_extend_multiprecision(&residues, q, p)
            .map_err(ExtendedTensorError::BaseExtension)?;
        for (limb_index, residue) in extended.into_iter().enumerate() {
            output[limb_index][coefficient_index] = residue;
        }
    }
    Ok(output)
}

fn add_rns_polynomials(lhs: &[Vec<u64>], rhs: &[Vec<u64>], moduli: &[u64]) -> Vec<Vec<u64>> {
    lhs.iter()
        .zip(rhs)
        .zip(moduli)
        .map(|((a, b), &q)| {
            a.iter()
                .zip(b)
                .map(|(&x, &y)| ((x as u128 + y as u128) % q as u128) as u64)
                .collect()
        })
        .collect()
}

fn tensor_in_basis(
    a0: &[Vec<u64>],
    a1: &[Vec<u64>],
    b0: &[Vec<u64>],
    b1: &[Vec<u64>],
    moduli: &[u64],
) -> Result<[Vec<Vec<u64>>; 3], ExtendedTensorError> {
    let d0 = rns_negacyclic_tensor_product(a0, b0, moduli).map_err(ExtendedTensorError::Tensor)?;
    let left =
        rns_negacyclic_tensor_product(a0, b1, moduli).map_err(ExtendedTensorError::Tensor)?;
    let right =
        rns_negacyclic_tensor_product(a1, b0, moduli).map_err(ExtendedTensorError::Tensor)?;
    let d1 = add_rns_polynomials(&left, &right, moduli);
    let d2 = rns_negacyclic_tensor_product(a1, b1, moduli).map_err(ExtendedTensorError::Tensor)?;
    Ok([d0, d1, d2])
}

/// Multiply two two-component ciphertext polynomials over the negacyclic ring.
///
/// The Q-basis coefficients are interpreted as their centered representatives.
/// Those same integer representatives are lifted into P before multiplication.
/// The tensor is then computed independently in Q and P, so corresponding
/// residues in the returned bases represent the same unreduced integer
/// tensor coefficients.
///
/// Returns d0=a0*b0, d1=a0*b1+a1*b0, d2=a1*b1 in both bases.
///
/// # Preconditions
///
/// The Q and P moduli must each be at least 2 and pairwise coprime across
/// their combined basis. All four input polynomials must have the same
/// nonzero dimension, with one limb per Q modulus and canonical residues.
pub fn exact_qp_ciphertext_tensor_product(
    a0_q: &[Vec<u64>],
    a1_q: &[Vec<u64>],
    b0_q: &[Vec<u64>],
    b1_q: &[Vec<u64>],
    q: &[u64],
    p: &[u64],
) -> Result<TensorComponents, ExtendedTensorError> {
    validate_combined_basis(q, p)?;
    validate_polynomial_set(&[a0_q, a1_q, b0_q, b1_q], q)?;

    let a0_p = extend_polynomial(a0_q, q, p)?;
    let a1_p = extend_polynomial(a1_q, q, p)?;
    let b0_p = extend_polynomial(b0_q, q, p)?;
    let b1_p = extend_polynomial(b1_q, q, p)?;

    let q_basis = tensor_in_basis(a0_q, a1_q, b0_q, b1_q, q)?;
    let p_basis = tensor_in_basis(&a0_p, &a1_p, &b0_p, &b1_p, p)?;

    Ok(TensorComponents { q_basis, p_basis })
}

#[cfg(test)]
mod tests {
    use super::{exact_qp_ciphertext_tensor_product, ExtendedTensorError};

    const Q: [u64; 2] = [5, 7];
    const P: [u64; 2] = [13, 17];

    fn encode_poly(poly: &[i128], basis: &[u64]) -> Vec<Vec<u64>> {
        basis
            .iter()
            .map(|&m| {
                poly.iter()
                    .map(|&x| x.rem_euclid(m as i128) as u64)
                    .collect()
            })
            .collect()
    }

    fn direct_negacyclic(a: &[i128], b: &[i128]) -> Vec<i128> {
        let n = a.len();
        let mut out = vec![0i128; n];
        for i in 0..n {
            for j in 0..n {
                let degree = i + j;
                let sign = if degree >= n { -1 } else { 1 };
                out[degree % n] += sign * a[i] * b[j];
            }
        }
        out
    }

    fn direct_tensor(a0: &[i128], a1: &[i128], b0: &[i128], b1: &[i128]) -> [Vec<i128>; 3] {
        let d0 = direct_negacyclic(a0, b0);
        let x = direct_negacyclic(a0, b1);
        let y = direct_negacyclic(a1, b0);
        let d1 = x.iter().zip(y).map(|(&u, v)| u + v).collect();
        let d2 = direct_negacyclic(a1, b1);
        [d0, d1, d2]
    }

    fn assert_basis_matches(actual: &[Vec<Vec<u64>>; 3], expected: &[Vec<i128>; 3], basis: &[u64]) {
        for component in 0..3 {
            for (limb_index, &modulus) in basis.iter().enumerate() {
                let expected_residues: Vec<u64> = expected[component]
                    .iter()
                    .map(|&x| x.rem_euclid(modulus as i128) as u64)
                    .collect();
                assert_eq!(actual[component][limb_index], expected_residues);
            }
        }
    }

    #[test]
    fn qp_tensor_matches_exact_integer_oracle_in_both_bases() {
        // Toy validation fixture only: Q=35, P=221, N=2, t=3.
        // P > t*N*Q+1 (221 > 211), and Q*P > N*Q^2 (7735 > 2450).
        let a0 = [-17, 16];
        let a1 = [3, -4];
        let b0 = [5, -6];
        let b1 = [-7, 8];

        let got = exact_qp_ciphertext_tensor_product(
            &encode_poly(&a0, &Q),
            &encode_poly(&a1, &Q),
            &encode_poly(&b0, &Q),
            &encode_poly(&b1, &Q),
            &Q,
            &P,
        )
        .unwrap();

        let expected = direct_tensor(&a0, &a1, &b0, &b1);
        assert_basis_matches(&got.q_basis, &expected, &Q);
        assert_basis_matches(&got.p_basis, &expected, &P);
    }

    #[test]
    fn centered_boundary_coefficients_are_lifted_exactly() {
        let a0 = [-17, 17];
        let a1 = [17, -17];
        let b0 = [1, -1];
        let b1 = [-1, 1];
        let got = exact_qp_ciphertext_tensor_product(
            &encode_poly(&a0, &Q),
            &encode_poly(&a1, &Q),
            &encode_poly(&b0, &Q),
            &encode_poly(&b1, &Q),
            &Q,
            &P,
        )
        .unwrap();
        let expected = direct_tensor(&a0, &a1, &b0, &b1);
        assert_basis_matches(&got.q_basis, &expected, &Q);
        assert_basis_matches(&got.p_basis, &expected, &P);
    }

    #[test]
    fn rejects_non_coprime_qp_union() {
        let bad_p = [13, 5];
        assert_eq!(
            exact_qp_ciphertext_tensor_product(
                &encode_poly(&[1, 0], &Q),
                &encode_poly(&[0, 1], &Q),
                &encode_poly(&[1, 1], &Q),
                &encode_poly(&[1, -1], &Q),
                &Q,
                &bad_p,
            ),
            Err(ExtendedTensorError::NonCoprimeCombinedBasis)
        );
    }

    #[test]
    fn rejects_inconsistent_polynomial_dimensions_across_limbs() {
        let malformed = vec![vec![1, 2], vec![1]];
        let valid = encode_poly(&[1, 0], &Q);
        assert_eq!(
            exact_qp_ciphertext_tensor_product(&malformed, &valid, &valid, &valid, &Q, &P,),
            Err(ExtendedTensorError::PolynomialDimensionMismatch)
        );
    }

    #[test]
    fn rejects_wrong_limb_count() {
        let valid = encode_poly(&[1, 0], &Q);
        let malformed = vec![vec![1, 0]];
        assert_eq!(
            exact_qp_ciphertext_tensor_product(&malformed, &valid, &valid, &valid, &Q, &P,),
            Err(ExtendedTensorError::LimbCountMismatch)
        );
    }
}
