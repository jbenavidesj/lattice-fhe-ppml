//! Exact small-modulus BFV decryption-phase reference for thesis Paper 1.
//!
//! Evaluates c0 + c1*s (two-component ciphertext) or
//! c0 + c1*s + c2*s^2 (three-component tensor ciphertext) in R_Q,
//! centers the resulting phase, and decodes round(t*v/Q) mod t using
//! R(x)=floor(x+1/2). This is a transparent correctness oracle, not an
//! optimized implementation, key-switching routine, or complete BFV scheme.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BfvDecryptionError {
    InvalidCiphertextModulus,
    InvalidPlaintextModulus,
    EmptyPolynomial,
    DimensionMismatch,
    ArithmeticOverflow,
}

fn validate(q: u64, t: u64, polys: &[&[u64]], secret: &[i64]) -> Result<usize, BfvDecryptionError> {
    if q < 2 || q > i64::MAX as u64 {
        return Err(BfvDecryptionError::InvalidCiphertextModulus);
    }
    if t < 2 || t > q {
        return Err(BfvDecryptionError::InvalidPlaintextModulus);
    }
    let n = secret.len();
    if n == 0 {
        return Err(BfvDecryptionError::EmptyPolynomial);
    }
    if polys.iter().any(|p| p.len() != n) {
        return Err(BfvDecryptionError::DimensionMismatch);
    }
    if polys.iter().flat_map(|p| p.iter()).any(|&x| x >= q) {
        return Err(BfvDecryptionError::DimensionMismatch);
    }
    Ok(n)
}

fn mul_poly_mod(a: &[u64], b: &[u64], q: u64) -> Result<Vec<u64>, BfvDecryptionError> {
    if a.is_empty() || a.len() != b.len() {
        return Err(BfvDecryptionError::DimensionMismatch);
    }
    let n = a.len();
    let mut out = vec![0u64; n];
    for i in 0..n {
        for j in 0..n {
            let degree = i + j;
            let k = degree % n;
            let product = (a[i] as i128)
                .checked_mul(b[j] as i128)
                .ok_or(BfvDecryptionError::ArithmeticOverflow)?;
            let signed = if degree >= n { -product } else { product };
            let term = signed.rem_euclid(q as i128) as u64;
            out[k] = ((out[k] as u128 + term as u128) % q as u128) as u64;
        }
    }
    Ok(out)
}

fn secret_residues(secret: &[i64], q: u64) -> Vec<u64> {
    secret
        .iter()
        .map(|&x| x.rem_euclid(q as i64) as u64)
        .collect()
}

fn add_assign_mod(dst: &mut [u64], src: &[u64], q: u64) {
    for (x, &y) in dst.iter_mut().zip(src) {
        *x = ((*x as u128 + y as u128) % q as u128) as u64;
    }
}

fn decode_phase(phase: &[u64], q: u64, t: u64) -> Result<Vec<u64>, BfvDecryptionError> {
    let mut message = Vec::with_capacity(phase.len());
    let q_i = q as i128;
    let t_i = t as i128;
    for &residue in phase {
        let centered = if residue > (q - 1) / 2 {
            residue as i128 - q_i
        } else {
            residue as i128
        };
        let numerator = centered
            .checked_mul(t_i)
            .ok_or(BfvDecryptionError::ArithmeticOverflow)?;
        let floor = numerator.div_euclid(q_i);
        let remainder = numerator.rem_euclid(q_i);
        let rounded = floor + if 2 * remainder >= q_i { 1 } else { 0 };
        message.push(rounded.rem_euclid(t_i) as u64);
    }
    Ok(message)
}

/// Decrypt a two-component BFV ciphertext in R_Q and return coefficients mod t.
pub fn decrypt_two_component(
    c0: &[u64],
    c1: &[u64],
    secret: &[i64],
    q: u64,
    t: u64,
) -> Result<Vec<u64>, BfvDecryptionError> {
    validate(q, t, &[c0, c1], secret)?;
    let s = secret_residues(secret, q);
    let c1s = mul_poly_mod(c1, &s, q)?;
    let mut phase = c0.to_vec();
    add_assign_mod(&mut phase, &c1s, q);
    decode_phase(&phase, q, t)
}

/// Decrypt a three-component tensor ciphertext in R_Q using c0+c1*s+c2*s^2.
pub fn decrypt_three_component(
    c0: &[u64],
    c1: &[u64],
    c2: &[u64],
    secret: &[i64],
    q: u64,
    t: u64,
) -> Result<Vec<u64>, BfvDecryptionError> {
    validate(q, t, &[c0, c1, c2], secret)?;
    let s = secret_residues(secret, q);
    let s2 = mul_poly_mod(&s, &s, q)?;
    let c1s = mul_poly_mod(c1, &s, q)?;
    let c2s2 = mul_poly_mod(c2, &s2, q)?;
    let mut phase = c0.to_vec();
    add_assign_mod(&mut phase, &c1s, q);
    add_assign_mod(&mut phase, &c2s2, q);
    decode_phase(&phase, q, t)
}

#[cfg(test)]
mod tests {
    use super::{decrypt_three_component, decrypt_two_component, BfvDecryptionError};

    fn negacyclic(a: &[i128], b: &[i128]) -> Vec<i128> {
        let n = a.len();
        let mut out = vec![0i128; n];
        for i in 0..n {
            for j in 0..n {
                let d = i + j;
                out[d % n] += if d >= n { -a[i] * b[j] } else { a[i] * b[j] };
            }
        }
        out
    }

    fn decode_oracle(phase: &[i128], q: i128, t: i128) -> Vec<u64> {
        phase
            .iter()
            .map(|&x| {
                let r = x.rem_euclid(q);
                let centered = if r > (q - 1) / 2 { r - q } else { r };
                let numerator = centered * t;
                let rounded = numerator.div_euclid(q)
                    + if 2 * numerator.rem_euclid(q) >= q {
                        1
                    } else {
                        0
                    };
                rounded.rem_euclid(t) as u64
            })
            .collect()
    }

    fn encode(x: &[i128], q: u64) -> Vec<u64> {
        x.iter().map(|&v| v.rem_euclid(q as i128) as u64).collect()
    }

    #[test]
    fn two_component_decryption_matches_independent_integer_oracle() {
        let q = 257u64;
        let t = 17u64;
        let c0 = [-30, 7, 100, -111];
        let c1 = [3, -5, 9, 2];
        let s = [1i128, -1, 2, 0];
        let phase = {
            let mut x = c0.to_vec();
            let prod = negacyclic(&c1, &s);
            for i in 0..x.len() {
                x[i] += prod[i];
            }
            x
        };
        let got =
            decrypt_two_component(&encode(&c0, q), &encode(&c1, q), &[1, -1, 2, 0], q, t).unwrap();
        assert_eq!(got, decode_oracle(&phase, q as i128, t as i128));
    }

    #[test]
    fn three_component_decryption_matches_independent_integer_oracle() {
        let q = 257u64;
        let t = 17u64;
        let c0 = [-30i128, 7, 100, -111];
        let c1 = [3i128, -5, 9, 2];
        let c2 = [4i128, 6, -8, 1];
        let s = [1i128, -1, 2, 0];
        let s2 = negacyclic(&s, &s);
        let c1s = negacyclic(&c1, &s);
        let c2s2 = negacyclic(&c2, &s2);
        let mut phase = c0.to_vec();
        for i in 0..phase.len() {
            phase[i] += c1s[i] + c2s2[i];
        }
        let got = decrypt_three_component(
            &encode(&c0, q),
            &encode(&c1, q),
            &encode(&c2, q),
            &[1, -1, 2, 0],
            q,
            t,
        )
        .unwrap();
        assert_eq!(got, decode_oracle(&phase, q as i128, t as i128));
    }

    #[test]
    fn three_component_zero_secret_reduces_to_c0() {
        let got = decrypt_three_component(
            &[0, 1, 2, 3],
            &[4, 5, 6, 7],
            &[8, 9, 10, 11],
            &[0, 0, 0, 0],
            257,
            17,
        )
        .unwrap();
        assert_eq!(got, decode_oracle(&[0, 1, 2, 3], 257, 17));
    }

    #[test]
    fn rejects_invalid_shapes_and_moduli() {
        assert_eq!(
            decrypt_two_component(&[1], &[1, 2], &[1], 17, 3),
            Err(BfvDecryptionError::DimensionMismatch)
        );
        assert_eq!(
            decrypt_two_component(&[1], &[1], &[1], 1, 3),
            Err(BfvDecryptionError::InvalidCiphertextModulus)
        );
        assert_eq!(
            decrypt_two_component(&[1], &[1], &[1], 17, 1),
            Err(BfvDecryptionError::InvalidPlaintextModulus)
        );
        assert_eq!(
            decrypt_two_component(&[1], &[1], &[1], 17, 18),
            Err(BfvDecryptionError::InvalidPlaintextModulus)
        );
        assert_eq!(
            decrypt_two_component(&[], &[], &[], 17, 3),
            Err(BfvDecryptionError::EmptyPolynomial)
        );
    }

    #[test]
    fn negacyclic_secret_square_wraps_with_negative_sign() {
        let got = decrypt_three_component(
            &[0, 0, 0, 0],
            &[0, 0, 0, 0],
            &[1, 0, 0, 0],
            &[0, 0, 0, 2],
            257,
            17,
        )
        .unwrap();
        // s=2X^3, s^2=-4X^2 in Z[X]/(X^4+1); phase=-4X^2.
        assert_eq!(got, decode_oracle(&[0, 0, -4, 0], 257, 17));
    }
}
