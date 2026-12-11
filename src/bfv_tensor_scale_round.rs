//! Integrated exact QP tensor-product plus BFV scale-and-round reference.
//!
//! This module composes the exact centered Q-to-P tensor bridge with the
//! arbitrary-precision scale-and-round oracle. It is a correctness integration
//! test/reference path, not an optimized RNS implementation or full BFV scheme.

use crate::bfv_scale_round::{exact_bfv_scale_round_component, BfvScaleRoundError};
use crate::rns_extended_tensor::{
    exact_qp_ciphertext_tensor_product, ExtendedTensorError, TensorComponents,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BfvTensorScaleError {
    Tensor(ExtendedTensorError),
    ScaleRound(BfvScaleRoundError),
}

/// The three BFV tensor components after exact coefficient scale-and-round.
/// Each component is limb-major over the Q basis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScaledTensorComponents {
    pub q_basis: [Vec<Vec<u64>>; 3],
}

/// Scale-and-round d0, d1, and d2 from an already constructed QP tensor.
///
/// # Preconditions
///
/// For every component and coefficient, the Q- and P-basis residues must
/// represent the same unreduced integer tensor coefficient. The caller is
/// responsible for this cross-basis consistency; this function cannot
/// independently verify the common integer origin of the residues.
///
/// The tensor must also satisfy the centered-input assumptions and
/// coefficient bounds required by `exact_bfv_scale_round_component`.
///
/// The integrated `exact_qp_tensor_product_and_scale_round` function
/// establishes the cross-basis consistency by constructing both bases
/// from the same centered Q-basis ciphertext coefficients.
pub fn exact_scale_round_tensor_components(
    tensor: &TensorComponents,
    q_moduli: &[u64],
    p_moduli: &[u64],
    plaintext_modulus: u64,
    ring_dimension: usize,
) -> Result<ScaledTensorComponents, BfvTensorScaleError> {
    let mut scaled = Vec::with_capacity(3);
    for component in 0..3 {
        let result = exact_bfv_scale_round_component(
            &tensor.q_basis[component],
            &tensor.p_basis[component],
            q_moduli,
            p_moduli,
            plaintext_modulus,
            ring_dimension,
        )
        .map_err(BfvTensorScaleError::ScaleRound)?;
        scaled.push(result);
    }
    let q_basis: [Vec<Vec<u64>>; 3] = scaled
        .try_into()
        .expect("exactly three tensor components are processed");
    Ok(ScaledTensorComponents { q_basis })
}

/// Complete exact reference composition: centered Q-to-P lift, tensor
/// multiplication in Q and P, then coefficientwise BFV scale-and-round.
///
/// The common centered Q-basis input representatives establish matching
/// integer tensor coefficients across Q and P before scale-and-round.
/// This is an exact reference path, not an optimized RNS implementation
/// or a complete BFV multiplication operation with relinearization.
pub fn exact_qp_tensor_product_and_scale_round(
    a0_q: &[Vec<u64>],
    a1_q: &[Vec<u64>],
    b0_q: &[Vec<u64>],
    b1_q: &[Vec<u64>],
    q_moduli: &[u64],
    p_moduli: &[u64],
    plaintext_modulus: u64,
) -> Result<ScaledTensorComponents, BfvTensorScaleError> {
    let tensor = exact_qp_ciphertext_tensor_product(a0_q, a1_q, b0_q, b1_q, q_moduli, p_moduli)
        .map_err(BfvTensorScaleError::Tensor)?;
    let ring_dimension = a0_q
        .first()
        .map(|limb| limb.len())
        .ok_or(BfvTensorScaleError::Tensor(
            ExtendedTensorError::PolynomialDimensionMismatch,
        ))?;
    exact_scale_round_tensor_components(
        &tensor,
        q_moduli,
        p_moduli,
        plaintext_modulus,
        ring_dimension,
    )
}

#[cfg(test)]
mod tests {
    use super::{exact_qp_tensor_product_and_scale_round, BfvTensorScaleError};
    use crate::bfv_scale_round::BfvScaleRoundError;
    use crate::rns_extended_tensor::ExtendedTensorError;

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

    fn negacyclic(a: &[i128], b: &[i128]) -> Vec<i128> {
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

    fn round_scale(x: i128, q: i128, t: i128) -> i128 {
        let numerator = x * t;
        let floor = numerator.div_euclid(q);
        let remainder = numerator.rem_euclid(q);
        floor + if 2 * remainder >= q { 1 } else { 0 }
    }

    fn expected_tensor(
        a0: &[i128],
        a1: &[i128],
        b0: &[i128],
        b1: &[i128],
        t: i128,
    ) -> [Vec<i128>; 3] {
        let d0 = negacyclic(a0, b0);
        let x = negacyclic(a0, b1);
        let y = negacyclic(a1, b0);
        let d1: Vec<i128> = x.iter().zip(y).map(|(&u, v)| u + v).collect();
        let d2 = negacyclic(a1, b1);
        [d0, d1, d2].map(|v| v.into_iter().map(|x| round_scale(x, 35, t)).collect())
    }

    fn assert_scaled_matches(actual: &[Vec<Vec<u64>>; 3], expected: &[Vec<i128>; 3]) {
        for component in 0..3 {
            for (limb, &modulus) in Q.iter().enumerate() {
                let residues: Vec<u64> = expected[component]
                    .iter()
                    .map(|&x| x.rem_euclid(modulus as i128) as u64)
                    .collect();
                assert_eq!(actual[component][limb], residues);
            }
        }
    }

    #[test]
    fn complete_qp_tensor_scale_round_matches_direct_integer_oracle() {
        // Toy fixture only: Q=35, P=221, N=2, t=3.
        // P > t*N*Q+1 (221 > 211), and Q*P > N*Q^2 (7735 > 2450).
        let a0 = [-17, 16];
        let a1 = [3, -4];
        let b0 = [5, -6];
        let b1 = [-7, 8];

        let got = exact_qp_tensor_product_and_scale_round(
            &encode_poly(&a0, &Q),
            &encode_poly(&a1, &Q),
            &encode_poly(&b0, &Q),
            &encode_poly(&b1, &Q),
            &Q,
            &P,
            3,
        )
        .unwrap();

        let expected = expected_tensor(&a0, &a1, &b0, &b1, 3);
        assert_scaled_matches(&got.q_basis, &expected);
    }

    #[test]
    fn rejects_auxiliary_basis_that_is_too_small_for_scale_round() {
        let q = [5, 7];
        let p = [13, 17];
        let a0 = encode_poly(&[1, 0], &q);
        let a1 = encode_poly(&[0, 1], &q);
        assert_eq!(
            exact_qp_tensor_product_and_scale_round(&a0, &a1, &a0, &a1, &q, &p, 4,),
            Err(BfvTensorScaleError::ScaleRound(
                BfvScaleRoundError::InsufficientScaleRange,
            )),
        );
    }

    fn reconstruct_q_component(limbs: &[Vec<u64>]) -> Vec<u64> {
        (0..limbs[0].len())
            .map(|i| {
                (0..35u64)
                    .find(|&x| x % 5 == limbs[0][i] && x % 7 == limbs[1][i])
                    .expect("coprime toy Q basis has a unique CRT representative")
            })
            .collect()
    }

    #[test]
    fn toy_tensor_scale_round_then_decryption_recovers_plaintext_product() {
        use crate::bfv_decryption_reference::decrypt_three_component;

        // Q=35, t=3, Delta=floor(Q/t)=11, P=221, N=2.
        // This deliberately simple fixture uses c1=0: it tests composition of
        // the tensor/scale-round path with the decryption decoder, not general
        // ciphertext multiplication or a full BFV encryption construction.
        let cases = [
            (1i128, 1i128, 1u64),
            (1i128, -1i128, 2u64), // -1 represents plaintext 2 modulo 3.
            (-1i128, -1i128, 1u64),
        ];

        for (left_signed, right_signed, expected_product) in cases {
            let a0 = [11 * left_signed, 0];
            let b0 = [11 * right_signed, 0];
            let zero = [0i128, 0];

            let scaled = exact_qp_tensor_product_and_scale_round(
                &encode_poly(&a0, &Q),
                &encode_poly(&zero, &Q),
                &encode_poly(&b0, &Q),
                &encode_poly(&zero, &Q),
                &Q,
                &P,
                3,
            )
            .unwrap();

            let c0 = reconstruct_q_component(&scaled.q_basis[0]);
            let c1 = reconstruct_q_component(&scaled.q_basis[1]);
            let c2 = reconstruct_q_component(&scaled.q_basis[2]);
            let decoded = decrypt_three_component(&c0, &c1, &c2, &[0, 0], 35, 3).unwrap();

            assert_eq!(decoded, vec![expected_product, 0]);
        }
    }

    #[test]
    fn toy_tensor_scale_round_decrypts_with_nonzero_components_and_secret() {
        use crate::bfv_decryption_reference::decrypt_three_component;

        // Q=35, t=3, Delta=11, P=221, N=2.
        // Both inputs have nonzero c1 and share nonzero secret s=1+X.
        // c0+c1*s = [11, 0], representing Delta times plaintext 1.
        let a0 = [10i128, -1];
        let a1 = [1i128, 0];
        let b0 = [10i128, -1];
        let b1 = [1i128, 0];
        let secret = [1i64, 1i64];

        let scaled = exact_qp_tensor_product_and_scale_round(
            &encode_poly(&a0, &Q),
            &encode_poly(&a1, &Q),
            &encode_poly(&b0, &Q),
            &encode_poly(&b1, &Q),
            &Q,
            &P,
            3,
        )
        .unwrap();

        let c0 = reconstruct_q_component(&scaled.q_basis[0]);
        let c1 = reconstruct_q_component(&scaled.q_basis[1]);
        let c2 = reconstruct_q_component(&scaled.q_basis[2]);
        let decoded = decrypt_three_component(&c0, &c1, &c2, &secret, 35, 3).unwrap();

        assert_eq!(decoded, vec![1, 0]);
    }

    fn centered_mod_q(value: i128) -> i128 {
        let residue = value.rem_euclid(35);
        if residue > 17 {
            residue - 35
        } else {
            residue
        }
    }

    fn make_toy_ciphertext(
        message: &[i128],
        c1: &[i128],
        secret: &[i128],
    ) -> (Vec<i128>, Vec<i128>) {
        let c1s = negacyclic(c1, secret);
        let c0 = message
            .iter()
            .zip(c1s)
            .map(|(&m, product)| centered_mod_q(11 * m - product))
            .collect();
        (c0, c1.to_vec())
    }

    #[test]
    fn deterministic_differential_tensor_decryption_corpus() {
        use crate::bfv_decryption_reference::decrypt_three_component;

        // Small exact differential corpus. Each input is constructed so that
        // c0+c1*s is Delta*m modulo Q, with Delta=floor(35/3)=11.
        // This exercises nonzero components, several nonzero secrets, signed
        // message coefficients, and negacyclic wraparound.
        let secrets: [[i128; 2]; 5] = [[1, 1], [1, -1], [2, 1], [1, 2], [-1, -1]];
        let messages: [[i128; 2]; 4] = [[1, 0], [-1, 1], [1, -1], [0, -1]];
        let masks: [[i128; 2]; 4] = [[1, 0], [0, 1], [-1, 1], [1, -1]];

        let mut checked = 0usize;
        for secret in secrets.iter() {
            for (i, message_a) in messages.iter().enumerate() {
                for (j, message_b) in messages.iter().enumerate() {
                    let (a0, a1) =
                        make_toy_ciphertext(message_a, &masks[(i + j) % masks.len()], secret);
                    let (b0, b1) = make_toy_ciphertext(
                        message_b,
                        &masks[(2 * i + j + 1) % masks.len()],
                        secret,
                    );

                    let scaled = exact_qp_tensor_product_and_scale_round(
                        &encode_poly(&a0, &Q),
                        &encode_poly(&a1, &Q),
                        &encode_poly(&b0, &Q),
                        &encode_poly(&b1, &Q),
                        &Q,
                        &P,
                        3,
                    )
                    .unwrap();

                    let c0 = reconstruct_q_component(&scaled.q_basis[0]);
                    let c1 = reconstruct_q_component(&scaled.q_basis[1]);
                    let c2 = reconstruct_q_component(&scaled.q_basis[2]);
                    let secret_i64: Vec<i64> = secret.iter().map(|&x| x as i64).collect();
                    let decoded =
                        decrypt_three_component(&c0, &c1, &c2, &secret_i64, 35, 3).unwrap();

                    let product = negacyclic(message_a, message_b);
                    let expected: Vec<u64> =
                        product.iter().map(|&x| x.rem_euclid(3) as u64).collect();
                    assert_eq!(
                        decoded, expected,
                        "differential mismatch for secret={:?}, m_a={:?}, m_b={:?}",
                        secret, message_a, message_b,
                    );
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 80);
    }

    #[test]
    fn records_nonzero_lift_quotient_counterexample_to_naive_product_claim() {
        use crate::bfv_decryption_reference::decrypt_three_component;

        // Exact counterexample: Q=35, P=221, t=3, N=2, Delta=11, s=-3.
        // Both input phases are congruent to Delta*(-1) modulo Q with zero
        // phase error, but their integer lift quotients are z_a=0 and z_b=-1.
        // Componentwise scale-and-round then decrypts to 0, not 1.
        let a0 = [-17i128, 0];
        let a1 = [-2i128, 0];
        let b0 = [-1i128, 0];
        let b1 = [15i128, 0];
        let secret = [-3i64, 0];

        assert_eq!(a0[0] + a1[0] * secret[0] as i128, -11);
        assert_eq!(b0[0] + b1[0] * secret[0] as i128, -46);
        assert_eq!((-11i128).rem_euclid(35), (-46i128).rem_euclid(35));

        let scaled = exact_qp_tensor_product_and_scale_round(
            &encode_poly(&a0, &Q),
            &encode_poly(&a1, &Q),
            &encode_poly(&b0, &Q),
            &encode_poly(&b1, &Q),
            &Q,
            &P,
            3,
        )
        .unwrap();

        let c0 = reconstruct_q_component(&scaled.q_basis[0]);
        let c1 = reconstruct_q_component(&scaled.q_basis[1]);
        let c2 = reconstruct_q_component(&scaled.q_basis[2]);

        assert_eq!(c0, vec![1, 0]);
        assert_eq!(c1, vec![13, 0]); // -22 mod 35
        assert_eq!(c2, vec![32, 0]); // -3 mod 35

        let decoded = decrypt_three_component(&c0, &c1, &c2, &secret, 35, 3).unwrap();
        assert_eq!(decoded, vec![0, 0]);
        assert_ne!(decoded, vec![1, 0]); // Expected (-1)*(-1) mod 3.
    }

    #[test]
    fn propagates_invalid_tensor_basis() {
        let q = [5, 7];
        let p = [13, 5];
        let a0 = encode_poly(&[1, 0], &q);
        let a1 = encode_poly(&[0, 1], &q);
        assert_eq!(
            exact_qp_tensor_product_and_scale_round(&a0, &a1, &a0, &a1, &q, &p, 3,),
            Err(BfvTensorScaleError::Tensor(
                ExtendedTensorError::NonCoprimeCombinedBasis,
            )),
        );
    }
}
