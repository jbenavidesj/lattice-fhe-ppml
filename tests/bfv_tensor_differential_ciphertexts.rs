//! Differential tests for QP integer-lift and modular-centered BFV tensor scaling.
//!
//! These tests use ciphertexts produced by the deterministic reference
//! encryption routines. They verify the exact coefficient quotient identity
//! and the resulting decryption-phase discrepancy; they do not claim a
//! complete BFV multiplication proof or production security.

use lattice_fhe_ppml::bfv_decryption_reference::decrypt_three_component;
use lattice_fhe_ppml::bfv_encryption_reference::{encrypt_reference, generate_key_reference};
use lattice_fhe_ppml::bfv_modular_tensor_scale_round::exact_bfv_modular_tensor_scale_round;
use lattice_fhe_ppml::bfv_noise_bounds::bfv_modular_tensor_quotient_bound;
use lattice_fhe_ppml::bfv_tensor_scale_round::{
    exact_qp_tensor_product_and_scale_round, ScaledTensorComponents,
};
use lattice_fhe_ppml::rns_extended_tensor::exact_qp_ciphertext_tensor_product;

const Q_LIMBS: [u64; 2] = [5, 7];
const P_LIMBS: [u64; 2] = [13, 17];
const Q: i128 = 35;
const T: i128 = 3;
const N: usize = 2;

fn encode_q(poly: &[u64]) -> Vec<Vec<u64>> {
    Q_LIMBS
        .iter()
        .map(|&m| poly.iter().map(|&x| x % m).collect())
        .collect()
}

fn centered(x: u64) -> i128 {
    if x > 17 {
        x as i128 - Q
    } else {
        x as i128
    }
}

fn centered_poly(poly: &[u64]) -> Vec<i128> {
    poly.iter().map(|&x| centered(x)).collect()
}

fn negacyclic(a: &[i128], b: &[i128]) -> Vec<i128> {
    assert_eq!(a.len(), b.len());
    let n = a.len();
    let mut out = vec![0i128; n];
    for i in 0..n {
        for j in 0..n {
            let degree = i + j;
            let product = a[i] * b[j];
            if degree >= n {
                out[degree % n] -= product;
            } else {
                out[degree] += product;
            }
        }
    }
    out
}

fn raw_tensor(a0: &[i128], a1: &[i128], b0: &[i128], b1: &[i128]) -> [Vec<i128>; 3] {
    let d0 = negacyclic(a0, b0);
    let left = negacyclic(a0, b1);
    let right = negacyclic(a1, b0);
    let d1 = left.iter().zip(right).map(|(&x, y)| x + y).collect();
    let d2 = negacyclic(a1, b1);
    [d0, d1, d2]
}

fn centered_mod_q(x: i128) -> i128 {
    let r = x.rem_euclid(Q);
    if r > 17 {
        r - Q
    } else {
        r
    }
}

fn reconstruct_centered(limbs: &[Vec<u64>]) -> Vec<i128> {
    assert_eq!(limbs.len(), Q_LIMBS.len());
    (0..limbs[0].len())
        .map(|i| {
            let r5 = limbs[0][i] as i128;
            let r7 = limbs[1][i] as i128;
            let canonical = (0..35i128)
                .find(|x| x % 5 == r5 && x % 7 == r7)
                .expect("CRT residues must identify one element modulo 35");
            centered_mod_q(canonical)
        })
        .collect()
}

fn scaled_centered(scaled: &ScaledTensorComponents) -> [Vec<i128>; 3] {
    core::array::from_fn(|component| reconstruct_centered(&scaled.q_basis[component]))
}

fn phase(ciphertext: &[Vec<i128>; 3], secret: &[i128]) -> Vec<i128> {
    let s2 = negacyclic(secret, secret);
    let c1s = negacyclic(&ciphertext[1], secret);
    let c2s2 = negacyclic(&ciphertext[2], &s2);
    (0..N)
        .map(|i| (ciphertext[0][i] + c1s[i] + c2s2[i]).rem_euclid(Q))
        .collect()
}

fn assert_phase_difference_matches_quotients(
    qp: &[Vec<i128>; 3],
    modular: &[Vec<i128>; 3],
    raw: &[Vec<i128>; 3],
    secret: &[i128],
) {
    let quotients: [Vec<i128>; 3] = core::array::from_fn(|component| {
        (0..N)
            .map(|i| {
                let centered_raw = centered_mod_q(raw[component][i]);
                let numerator = raw[component][i] - centered_raw;
                assert_eq!(numerator.rem_euclid(Q), 0);
                numerator / Q
            })
            .collect()
    });

    for component in 0..3 {
        for i in 0..N {
            // R(t*D/Q) - R(t*D_hat/Q) = t*h exactly.
            assert_eq!(
                (qp[component][i] - modular[component][i]).rem_euclid(Q),
                (T * quotients[component][i]).rem_euclid(Q),
                "component={component}, coefficient={i}",
            );
        }
    }

    let h1s = negacyclic(&quotients[1], secret);
    let s2 = negacyclic(secret, secret);
    let h2s2 = negacyclic(&quotients[2], &s2);
    let expected_phase_delta: Vec<i128> = (0..N)
        .map(|i| (T * (quotients[0][i] + h1s[i] + h2s2[i])).rem_euclid(Q))
        .collect();

    let qp_phase = phase(qp, secret);
    let modular_phase = phase(modular, secret);
    for i in 0..N {
        assert_eq!(
            (qp_phase[i] - modular_phase[i]).rem_euclid(Q),
            expected_phase_delta[i],
            "phase discrepancy at coefficient {i}",
        );
    }
}

fn assert_direct_modular_g_bound_and_phase_identity(
    raw: &[Vec<i128>; 3],
    modular: &[Vec<i128>; 3],
    secret: &[i128],
    key_error: &[i64],
    randomness: &[i64],
    error1: &[i64],
    error2: &[i64],
    message_a: &[u64],
    message_b: &[u64],
) {
    // encrypt_reference uses canonical input coefficients m in [0,t), not
    // centered input representatives. For this N=2, eta=1 corpus,
    // E_enc <= (2N+1)eta = 5 and M_i = t-1 = 2.
    let key_error: Vec<i128> = key_error.iter().map(|&x| x as i128).collect();
    let randomness: Vec<i128> = randomness.iter().map(|&x| x as i128).collect();
    let error1: Vec<i128> = error1.iter().map(|&x| x as i128).collect();
    let error2: Vec<i128> = error2.iter().map(|&x| x as i128).collect();
    let epsilon = add_poly(
        &add_poly(&negacyclic(&key_error, &randomness), &error1),
        &negacyclic(&error2, secret),
    );

    let delta = Q / T;
    let a_phase = |message: &[u64]| -> Vec<i128> {
        (0..N)
            .map(|i| delta * message[i] as i128 + epsilon[i])
            .collect()
    };
    let a1 = a_phase(message_a);
    let a2 = a_phase(message_b);

    let d_hat: [Vec<i128>; 3] =
        core::array::from_fn(|j| (0..N).map(|i| centered_mod_q(raw[j][i])).collect());
    let s2 = negacyclic(secret, secret);
    let u = add_poly(
        &add_poly(&d_hat[0], &negacyclic(&d_hat[1], secret)),
        &negacyclic(&d_hat[2], &s2),
    );
    let a_product = negacyclic(&a1, &a2);

    let g: Vec<i128> = (0..N)
        .map(|i| {
            let numerator = u[i] - a_product[i];
            assert_eq!(numerator.rem_euclid(Q), 0, "U-A1*A2 must be divisible by Q");
            numerator / Q
        })
        .collect();

    let e_enc = 5u128;
    let g_bound = bfv_modular_tensor_quotient_bound(
        N,
        T as u128,
        Q as u128,
        secret.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0),
        (T - 1) as u128,
        e_enc,
        (T - 1) as u128,
        e_enc,
    )
    .expect("the integration-test parameters must produce a valid G bound")
        as i128;
    let observed_g = g.iter().map(|x| x.abs()).max().unwrap_or(0);
    assert!(
        observed_g <= g_bound,
        "observed quotient maximum {observed_g} exceeds helper-derived G {g_bound}"
    );
    for (i, &coefficient) in g.iter().enumerate() {
        assert!(
            coefficient.abs() <= g_bound,
            "g coefficient {i} exceeds G: {} > {g_bound}",
            coefficient.abs()
        );
    }

    // The modular output representatives are Y_j = R(t*Dhat_j/Q).
    // Verify the exact rational rounding residual without floating point.
    let phi_out = add_poly(
        &add_poly(&modular[0], &negacyclic(&modular[1], secret)),
        &negacyclic(&modular[2], &s2),
    );
    let rounding_residual: Vec<i128> = (0..N).map(|i| Q * phi_out[i] - T * u[i]).collect();
    let residual_bound_twice = Q * (1 + N as i128 + (N * N) as i128);
    for (i, &residual) in rounding_residual.iter().enumerate() {
        assert!(
            2 * residual.abs() <= residual_bound_twice,
            "componentwise rounding residual exceeds its bound at coefficient {i}"
        );
    }

    for i in 0..N {
        assert_eq!(
            Q * phi_out[i],
            T * a_product[i] + Q * T * g[i] + rounding_residual[i],
            "direct modular phase identity failed at coefficient {i}"
        );
    }
}

fn add_poly(a: &[i128], b: &[i128]) -> Vec<i128> {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(&x, &y)| x + y).collect()
}

fn run_case(
    a: [u64; N],
    secret: [i64; N],
    key_error: [i64; N],
    randomness: [i64; N],
    error1: [i64; N],
    error2: [i64; N],
    message_a: [u64; N],
    message_b: [u64; N],
) -> bool {
    let public_key = generate_key_reference(&a, &secret, &key_error, 35).unwrap();
    let left = encrypt_reference(
        &public_key,
        &randomness,
        &error1,
        &error2,
        &message_a,
        35,
        3,
    )
    .unwrap();
    let right = encrypt_reference(
        &public_key,
        &randomness,
        &error1,
        &error2,
        &message_b,
        35,
        3,
    )
    .unwrap();

    let a0 = centered_poly(&left.c0);
    let a1 = centered_poly(&left.c1);
    let b0 = centered_poly(&right.c0);
    let b1 = centered_poly(&right.c1);
    let raw = raw_tensor(&a0, &a1, &b0, &b1);

    let tensor = exact_qp_ciphertext_tensor_product(
        &encode_q(&left.c0),
        &encode_q(&left.c1),
        &encode_q(&right.c0),
        &encode_q(&right.c1),
        &Q_LIMBS,
        &P_LIMBS,
    )
    .unwrap();

    let qp_scaled = exact_qp_tensor_product_and_scale_round(
        &encode_q(&left.c0),
        &encode_q(&left.c1),
        &encode_q(&right.c0),
        &encode_q(&right.c1),
        &Q_LIMBS,
        &P_LIMBS,
        3,
    )
    .unwrap();

    let modular_scaled =
        exact_bfv_modular_tensor_scale_round(&tensor.q_basis, &Q_LIMBS, 3).unwrap();

    let qp = scaled_centered(&qp_scaled);
    let modular: [Vec<i128>; 3] =
        core::array::from_fn(|component| reconstruct_centered(&modular_scaled[component]));
    let secret_i128: Vec<i128> = secret.iter().map(|&x| x as i128).collect();

    assert_phase_difference_matches_quotients(&qp, &modular, &raw, &secret_i128);
    assert_direct_modular_g_bound_and_phase_identity(
        &raw,
        &modular,
        &secret_i128,
        &key_error,
        &randomness,
        &error1,
        &error2,
        &message_a,
        &message_b,
    );

    // Keep the actual decryption calls in the test corpus as an end-to-end
    // check of each operator's produced three-component ciphertext.
    let qp_residues: [Vec<u64>; 3] = core::array::from_fn(|component| {
        (0..N)
            .map(|i| qp[component][i].rem_euclid(Q) as u64)
            .collect()
    });
    let modular_residues: [Vec<u64>; 3] = core::array::from_fn(|component| {
        (0..N)
            .map(|i| modular[component][i].rem_euclid(Q) as u64)
            .collect()
    });
    let qp_decoded = decrypt_three_component(
        &qp_residues[0],
        &qp_residues[1],
        &qp_residues[2],
        &secret,
        35,
        3,
    )
    .unwrap();
    let modular_decoded = decrypt_three_component(
        &modular_residues[0],
        &modular_residues[1],
        &modular_residues[2],
        &secret,
        35,
        3,
    )
    .unwrap();

    assert_eq!(qp_decoded.len(), N);
    assert_eq!(modular_decoded.len(), N);
    qp_decoded != modular_decoded
}

#[test]
fn generated_ciphertext_corpus_satisfies_exact_tensor_lift_identity() {
    // Deterministic caller-supplied samples: cases 0-2 are noiseless;
    // cases 3-5 use small nonzero key/encryption errors.
    let cases = [
        (
            [1, 0],
            [1, 0],
            [0, 0],
            [1, 0],
            [0, 0],
            [0, 0],
            [1, 0],
            [1, 0],
        ),
        (
            [2, 1],
            [1, 1],
            [0, 0],
            [1, 0],
            [0, 0],
            [0, 0],
            [1, 1],
            [2, 0],
        ),
        (
            [3, 2],
            [1, -1],
            [0, 0],
            [0, 1],
            [0, 0],
            [0, 0],
            [2, 1],
            [1, 2],
        ),
        (
            [1, 2],
            [1, 0],
            [1, 0],
            [1, 0],
            [1, 0],
            [0, 1],
            [1, 0],
            [2, 1],
        ),
        (
            [2, 3],
            [1, -1],
            [0, 1],
            [0, 1],
            [1, 0],
            [0, -1],
            [2, 0],
            [1, 1],
        ),
        (
            [4, 1],
            [1, 1],
            [-1, 0],
            [1, 0],
            [0, -1],
            [1, 0],
            [1, 2],
            [2, 2],
        ),
        (
            [2, 4],
            [1, 0],
            [0, -1],
            [0, 1],
            [-1, 0],
            [1, 0],
            [2, 1],
            [0, 2],
        ),
        (
            [3, 1],
            [0, 1],
            [1, -1],
            [1, 0],
            [0, 1],
            [-1, 0],
            [1, 2],
            [2, 1],
        ),
        (
            [1, 4],
            [-1, 1],
            [-1, 0],
            [0, 1],
            [1, -1],
            [0, 1],
            [2, 2],
            [1, 0],
        ),
        (
            [4, 3],
            [1, -1],
            [0, 1],
            [-1, 0],
            [0, -1],
            [1, 1],
            [0, 2],
            [2, 0],
        ),
    ];

    let mut differing_decodings = 0usize;
    for case_data in cases {
        let (a, secret, key_error, randomness, error1, error2, message_a, message_b) = case_data;
        if run_case(
            a, secret, key_error, randomness, error1, error2, message_a, message_b,
        ) {
            differing_decodings += 1;
        }
    }

    assert!(
        differing_decodings > 0,
        "the deterministic corpus must expose at least one different decoded result",
    );
}
