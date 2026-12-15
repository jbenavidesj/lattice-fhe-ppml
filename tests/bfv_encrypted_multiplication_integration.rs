use lattice_fhe_ppml::bfv_decryption_reference::decrypt_three_component;
use lattice_fhe_ppml::bfv_encryption_reference::{encrypt_reference, generate_key_reference};
use lattice_fhe_ppml::bfv_tensor_scale_round::exact_qp_tensor_product_and_scale_round;

const Q: [u64; 2] = [5, 7];
const P: [u64; 2] = [13, 17];

fn encode_q_poly(poly: &[u64]) -> Vec<Vec<u64>> {
    Q.iter()
        .map(|&modulus| poly.iter().map(|&x| x % modulus).collect())
        .collect()
}

// Reconstruct the canonical representative modulo Q=5*7=35.
fn reconstruct_q(residues: &[Vec<u64>]) -> Vec<u64> {
    assert_eq!(residues.len(), 2);

    residues[0]
        .iter()
        .zip(&residues[1])
        .map(|(&r5, &r7)| {
            let difference = (r7 + 7 - (r5 % 7)) % 7;
            let k = (3 * difference) % 7;
            r5 + 5 * k
        })
        .collect()
}

#[test]
fn noiseless_encrypted_multiplication_roundtrips_through_three_component_decryption() {
    // Toy reference fixture: Q=35, P=221, t=3, N=2.
    // P > t*N*Q+1: 221 > 211.
    // Q*P > N*Q^2: 7735 > 2450.

    let q = 35;
    let t = 3;

    let a = [1u64, 0];
    let secret = [1i64, 0];
    let zero = [0i64, 0];
    let randomness = [1i64, 0];
    let message = [1u64, 0];

    // Deterministic key generation and noiseless encryption.
    let public_key = generate_key_reference(&a, &secret, &zero, q).unwrap();

    assert_eq!(public_key.b, vec![34, 0]);

    let ciphertext_a =
        encrypt_reference(&public_key, &randomness, &zero, &zero, &message, q, t).unwrap();

    let ciphertext_b =
        encrypt_reference(&public_key, &randomness, &zero, &zero, &message, q, t).unwrap();

    assert_eq!(ciphertext_a.c0, vec![10, 0]);
    assert_eq!(ciphertext_a.c1, vec![1, 0]);

    // Exact Q/P tensor product followed by coefficientwise scale-and-round.
    let scaled = exact_qp_tensor_product_and_scale_round(
        &encode_q_poly(&ciphertext_a.c0),
        &encode_q_poly(&ciphertext_a.c1),
        &encode_q_poly(&ciphertext_b.c0),
        &encode_q_poly(&ciphertext_b.c1),
        &Q,
        &P,
        t,
    )
    .unwrap();

    // Expected scaled tensor components:
    // d0 = round(3*100/35) = 9
    // d1 = round(3*20/35)  = 2
    // d2 = round(3*1/35)   = 0
    let c0 = reconstruct_q(&scaled.q_basis[0]);
    let c1 = reconstruct_q(&scaled.q_basis[1]);
    let c2 = reconstruct_q(&scaled.q_basis[2]);

    assert_eq!(c0, vec![9, 0]);
    assert_eq!(c1, vec![2, 0]);
    assert_eq!(c2, vec![0, 0]);

    // Decrypt the three-component ciphertext.
    let recovered = decrypt_three_component(&c0, &c1, &c2, &secret, q, t).unwrap();

    // Product in Z_3[X]/(X^2+1): [1,0] * [1,0] = [1,0].
    assert_eq!(recovered, vec![1, 0]);
}

#[test]
fn deterministic_encrypted_multiplication_corpus_matches_plaintext_products() {
    let q = 35;
    let t = 3;

    let a = [1u64, 0];
    let secret = [1i64, 1];
    let zero = [0i64, 0];
    let randomness = [1i64, 0];

    let public_key = generate_key_reference(&a, &secret, &zero, q).unwrap();

    let cases = [
        ([0u64, 1], [1u64, 1], [2u64, 1]),
        ([0u64, 2], [1u64, 0], [0u64, 2]),
        ([1u64, 1], [1u64, 0], [1u64, 1]),
    ];

    for (message_a, message_b, expected) in cases {
        let ciphertext_a =
            encrypt_reference(&public_key, &randomness, &zero, &zero, &message_a, q, t).unwrap();

        let ciphertext_b =
            encrypt_reference(&public_key, &randomness, &zero, &zero, &message_b, q, t).unwrap();

        let scaled = exact_qp_tensor_product_and_scale_round(
            &encode_q_poly(&ciphertext_a.c0),
            &encode_q_poly(&ciphertext_a.c1),
            &encode_q_poly(&ciphertext_b.c0),
            &encode_q_poly(&ciphertext_b.c1),
            &Q,
            &P,
            t,
        )
        .unwrap();

        let c0 = reconstruct_q(&scaled.q_basis[0]);
        let c1 = reconstruct_q(&scaled.q_basis[1]);
        let c2 = reconstruct_q(&scaled.q_basis[2]);

        let recovered = decrypt_three_component(&c0, &c1, &c2, &secret, q, t).unwrap();

        assert_eq!(
            recovered, expected,
            "multiplication mismatch: {:?} * {:?}",
            message_a, message_b,
        );
    }
}
