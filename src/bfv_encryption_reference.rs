//! Deterministic BFV key-generation and encryption reference.
//!
//! This module accepts caller-supplied samples. It does not implement
//! randomness, sampling, constant-time arithmetic, or a complete BFV scheme.

use crate::rns_negacyclic_tensor::{negacyclic_tensor_product_mod, NegacyclicTensorError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BfvEncryptionError {
    InvalidCiphertextModulus,
    InvalidPlaintextModulus,
    EmptyPolynomial,
    DimensionMismatch,
    NonCanonicalCoefficient,
    ArithmeticError,
}

impl From<NegacyclicTensorError> for BfvEncryptionError {
    fn from(_: NegacyclicTensorError) -> Self {
        Self::ArithmeticError
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BfvPublicKeyReference {
    pub b: Vec<u64>,
    pub a: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BfvCiphertextReference {
    pub c0: Vec<u64>,
    pub c1: Vec<u64>,
}

fn validate_dimension(n: usize, polys: &[&[i64]]) -> Result<(), BfvEncryptionError> {
    if n == 0 {
        return Err(BfvEncryptionError::EmptyPolynomial);
    }
    if polys.iter().any(|p| p.len() != n) {
        return Err(BfvEncryptionError::DimensionMismatch);
    }
    Ok(())
}

fn signed_residue(x: i64, q: u64) -> u64 {
    (x as i128).rem_euclid(q as i128) as u64
}

fn signed_polynomial_residues(poly: &[i64], q: u64) -> Vec<u64> {
    poly.iter().map(|&x| signed_residue(x, q)).collect()
}

fn add_signed_mod(dst: &mut [u64], src: &[i64], q: u64) {
    for (x, &y) in dst.iter_mut().zip(src) {
        *x = ((*x as u128 + signed_residue(y, q) as u128) % q as u128) as u64;
    }
}

fn add_unsigned_mod(dst: &mut [u64], src: &[u64], q: u64) {
    for (x, &y) in dst.iter_mut().zip(src) {
        *x = ((*x as u128 + y as u128) % q as u128) as u64;
    }
}

/// Generate the reference public key b = -a*s + e (mod q).
///
/// `a` must contain canonical residues; `s` and `e` are signed
/// coefficient vectors supplied by the caller.
pub fn generate_key_reference(
    a: &[u64],
    s: &[i64],
    e: &[i64],
    q: u64,
) -> Result<BfvPublicKeyReference, BfvEncryptionError> {
    if q < 2 {
        return Err(BfvEncryptionError::InvalidCiphertextModulus);
    }

    validate_dimension(a.len(), &[s, e])?;

    if a.iter().any(|&x| x >= q) {
        return Err(BfvEncryptionError::NonCanonicalCoefficient);
    }

    let s_residues = signed_polynomial_residues(s, q);
    let product = negacyclic_tensor_product_mod(a, &s_residues, q)?;

    let mut b: Vec<u64> = product
        .iter()
        .map(|&x| if x == 0 { 0 } else { q - x })
        .collect();

    add_signed_mod(&mut b, e, q);

    Ok(BfvPublicKeyReference { b, a: a.to_vec() })
}

/// Encrypt a canonical plaintext polynomial using caller-supplied samples.
///
/// Computes:
/// c0 = b*u + e1 + floor(q/t)*m (mod q)
/// c1 = a*u + e2 (mod q)
///
/// The plaintext coefficients must lie in [0,t).
pub fn encrypt_reference(
    public_key: &BfvPublicKeyReference,
    u: &[i64],
    e1: &[i64],
    e2: &[i64],
    message: &[u64],
    q: u64,
    t: u64,
) -> Result<BfvCiphertextReference, BfvEncryptionError> {
    if q < 2 {
        return Err(BfvEncryptionError::InvalidCiphertextModulus);
    }
    if t < 2 || t > q {
        return Err(BfvEncryptionError::InvalidPlaintextModulus);
    }

    let n = public_key.a.len();

    if n == 0 {
        return Err(BfvEncryptionError::EmptyPolynomial);
    }
    if public_key.b.len() != n
        || u.len() != n
        || e1.len() != n
        || e2.len() != n
        || message.len() != n
    {
        return Err(BfvEncryptionError::DimensionMismatch);
    }

    if public_key.a.iter().chain(&public_key.b).any(|&x| x >= q) {
        return Err(BfvEncryptionError::NonCanonicalCoefficient);
    }
    if message.iter().any(|&x| x >= t) {
        return Err(BfvEncryptionError::NonCanonicalCoefficient);
    }

    let u_residues = signed_polynomial_residues(u, q);

    let bu = negacyclic_tensor_product_mod(&public_key.b, &u_residues, q)?;
    let au = negacyclic_tensor_product_mod(&public_key.a, &u_residues, q)?;

    let mut c0 = bu;
    let mut c1 = au;

    add_signed_mod(&mut c0, e1, q);
    add_signed_mod(&mut c1, e2, q);

    let delta = q / t;
    let scaled_message: Vec<u64> = message
        .iter()
        .map(|&m| ((delta as u128 * m as u128) % q as u128) as u64)
        .collect();

    add_unsigned_mod(&mut c0, &scaled_message, q);

    Ok(BfvCiphertextReference { c0, c1 })
}
#[cfg(test)]
mod tests {
    use super::{encrypt_reference, generate_key_reference};
    use crate::bfv_decryption_reference::decrypt_two_component;

    fn negacyclic_signed(a: &[i64], b: &[i64]) -> Vec<i128> {
        let n = a.len();
        let mut out = vec![0i128; n];

        for i in 0..n {
            for j in 0..n {
                let degree = i + j;
                let product = (a[i] as i128) * (b[j] as i128);
                if degree >= n {
                    out[degree % n] -= product;
                } else {
                    out[degree] += product;
                }
            }
        }
        out
    }

    fn mod_q(x: i128, q: u64) -> u64 {
        x.rem_euclid(q as i128) as u64
    }

    #[test]
    fn key_generation_satisfies_public_key_relation() {
        let q = 257;
        let a = vec![3, 7, 11, 19];
        let s = vec![1, -1, 0, 1];
        let e = vec![1, 0, -1, 1];

        let pk = generate_key_reference(&a, &s, &e, q).unwrap();
        let product = negacyclic_signed(&a.iter().map(|&x| x as i64).collect::<Vec<_>>(), &s);

        for i in 0..a.len() {
            assert_eq!(
                mod_q(pk.b[i] as i128 + product[i], q),
                mod_q(e[i] as i128, q)
            );
        }
    }

    #[test]
    fn encryption_satisfies_exact_phase_identity() {
        let q = 257;
        let t = 17;
        let a = vec![3, 7, 11, 19];
        let s = vec![1, -1, 0, 1];
        let e = vec![1, 0, -1, 1];
        let u = vec![-1, 1, 0, -1];
        let e1 = vec![0, 1, -1, 0];
        let e2 = vec![1, -1, 0, 1];
        let message = vec![2, 5, 7, 11];

        let pk = generate_key_reference(&a, &s, &e, q).unwrap();
        let ct = encrypt_reference(&pk, &u, &e1, &e2, &message, q, t).unwrap();

        let bu_error = negacyclic_signed(&e, &u);
        let e2s_error = negacyclic_signed(&e2, &s);
        let delta = q / t;

        let c1s = negacyclic_signed(&ct.c1.iter().map(|&x| x as i64).collect::<Vec<_>>(), &s);

        for i in 0..message.len() {
            let lhs = mod_q(ct.c0[i] as i128 + c1s[i], q);
            let rhs = mod_q(
                delta as i128 * message[i] as i128 + bu_error[i] + e1[i] as i128 + e2s_error[i],
                q,
            );
            assert_eq!(lhs, rhs);
        }
    }

    #[test]
    fn noiseless_encryption_roundtrips() {
        let q = 257;
        let t = 17;
        let a = vec![3, 7, 11, 19];
        let s = vec![1, -1, 0, 1];
        let zero = vec![0; 4];
        let u = vec![-1, 1, 0, -1];
        let message = vec![0, 5, 12, 16];

        let pk = generate_key_reference(&a, &s, &zero, q).unwrap();
        let ct = encrypt_reference(&pk, &u, &zero, &zero, &message, q, t).unwrap();

        let decoded = decrypt_two_component(&ct.c0, &ct.c1, &s, q, t).unwrap();

        assert_eq!(decoded, message);
    }
}
