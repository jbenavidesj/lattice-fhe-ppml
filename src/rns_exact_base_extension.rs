//! Exact mixed-radix RNS base extension for doctoral Paper 1.
//!
//! This first Rust prototype deliberately limits the source product Q to u128.
//! It is a correctness bridge, not the final multi-precision implementation.
//! It is neither constant-time nor production cryptographic code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BaseExtensionError {
    EmptyBasis,
    InvalidModulus,
    NonCoprimeBasis,
    WrongResidueCount,
    NonCanonicalResidue,
    ProductOverflow,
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

fn validate_basis(basis: &[u64]) -> Result<(), BaseExtensionError> {
    if basis.is_empty() {
        return Err(BaseExtensionError::EmptyBasis);
    }
    if basis.iter().any(|&q| q < 2) {
        return Err(BaseExtensionError::InvalidModulus);
    }
    for i in 0..basis.len() {
        for j in (i + 1)..basis.len() {
            if gcd(basis[i], basis[j]) != 1 {
                return Err(BaseExtensionError::NonCoprimeBasis);
            }
        }
    }
    Ok(())
}

fn product_u128(basis: &[u64]) -> Result<u128, BaseExtensionError> {
    basis.iter().try_fold(1u128, |acc, &q| {
        acc.checked_mul(q as u128)
            .ok_or(BaseExtensionError::ProductOverflow)
    })
}

fn inverse_mod(a: u64, modulus: u64) -> Result<u64, BaseExtensionError> {
    // i128 safely contains the Euclidean coefficients for u64 operands.
    let (mut old_r, mut r) = (a as i128, modulus as i128);
    let (mut old_s, mut s) = (1i128, 0i128);
    while r != 0 {
        let quotient = old_r / r;
        (old_r, r) = (r, old_r - quotient * r);
        (old_s, s) = (s, old_s - quotient * s);
    }
    if old_r != 1 {
        return Err(BaseExtensionError::InverseDoesNotExist);
    }
    Ok(old_s.rem_euclid(modulus as i128) as u64)
}

fn mixed_radix_digits(residues: &[u64], source: &[u64]) -> Result<Vec<u64>, BaseExtensionError> {
    validate_basis(source)?;
    if residues.len() != source.len() {
        return Err(BaseExtensionError::WrongResidueCount);
    }
    for (&r, &q) in residues.iter().zip(source) {
        if r >= q {
            return Err(BaseExtensionError::NonCanonicalResidue);
        }
    }

    let mut digits = Vec::with_capacity(source.len());
    for i in 0..source.len() {
        let qi = source[i];
        let mut partial = 0u64;
        let mut prefix = 1u64;
        for j in 0..i {
            let term = ((digits[j] as u128 * prefix as u128) % qi as u128) as u64;
            partial = ((partial as u128 + term as u128) % qi as u128) as u64;
            prefix = ((prefix as u128 * (source[j] % qi) as u128) % qi as u128) as u64;
        }
        let inverse = inverse_mod(prefix, qi)?;
        let difference = (residues[i] as u128 + qi as u128 - partial as u128) % qi as u128;
        let digit = (difference * inverse as u128 % qi as u128) as u64;
        digits.push(digit);
    }
    Ok(digits)
}

/// Convert a canonical source residue vector to the residues of its centered
/// representative in a mutually-coprime target basis.
///
/// The source product must fit in u128. All modular products use u128
/// intermediates, which safely contain products of two u64 values.
pub fn exact_centered_base_extend_u128(
    residues: &[u64],
    source: &[u64],
    target: &[u64],
) -> Result<Vec<u64>, BaseExtensionError> {
    validate_basis(source)?;
    validate_basis(target)?;
    for &q in source {
        for &p in target {
            if gcd(q, p) != 1 {
                return Err(BaseExtensionError::NonCoprimeBasis);
            }
        }
    }
    let q_product = product_u128(source)?;
    let digits = mixed_radix_digits(residues, source)?;

    // Reconstruct the canonical mixed-radix value exactly, with checked u128.
    let mut canonical = 0u128;
    let mut prefix = 1u128;
    for (&digit, &modulus) in digits.iter().zip(source) {
        let term = (digit as u128)
            .checked_mul(prefix)
            .ok_or(BaseExtensionError::ProductOverflow)?;
        canonical = canonical
            .checked_add(term)
            .ok_or(BaseExtensionError::ProductOverflow)?;
        prefix = prefix
            .checked_mul(modulus as u128)
            .ok_or(BaseExtensionError::ProductOverflow)?;
    }
    if canonical >= q_product {
        return Err(BaseExtensionError::ProductOverflow);
    }

    // Match the oracle interval [-floor(Q/2), ceil(Q/2)-1].
    // For even Q, the midpoint Q/2 is the negative representative -Q/2.
    let is_negative = canonical > (q_product - 1) / 2;
    let mut output = Vec::with_capacity(target.len());
    for &p in target {
        let mut value = 0u64;
        let mut radix_prefix = 1u64;
        for (&digit, &q_modulus) in digits.iter().zip(source) {
            let term = (digit as u128 * radix_prefix as u128) % p as u128;
            value = ((value as u128 + term) % p as u128) as u64;
            radix_prefix = (radix_prefix as u128 * (q_modulus % p) as u128 % p as u128) as u64;
        }
        if is_negative {
            let q_mod_p = (q_product % p as u128) as u64;
            value = ((value as u128 + p as u128 - q_mod_p as u128) % p as u128) as u64;
        }
        output.push(value);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(x: i128, basis: &[u64]) -> Vec<u64> {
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
            let got =
                exact_centered_base_extend_u128(&encode(x, &source), &source, &target).unwrap();
            assert_eq!(got, encode(x, &target), "x={x}");
        }
    }

    #[test]
    fn deterministic_randomized_signed_values() {
        let source = [17, 19, 23, 29];
        let target = [31, 37, 41];
        let q = 17i128 * 19 * 23 * 29;
        let mut state = 0xB453_Eu64;
        for _ in 0..5000 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let x = (state as i128).rem_euclid(q) - q / 2;
            let got =
                exact_centered_base_extend_u128(&encode(x, &source), &source, &target).unwrap();
            assert_eq!(got, encode(x, &target));
        }
    }

    #[test]
    fn even_product_midpoint_uses_negative_tie() {
        let source = [2, 3, 5];
        let target = [7, 11];
        let x = 15i128;
        let got = exact_centered_base_extend_u128(&encode(x, &source), &source, &target).unwrap();
        assert_eq!(got, encode(-15, &target));
    }

    #[test]
    fn even_product_max_residue_decodes_as_negative_half() {
        let source = [2, 3, 5];
        let target = [7, 11];
        let got = exact_centered_base_extend_u128(&[1, 0, 0], &source, &target).unwrap();
        assert_eq!(got, encode(-15, &target));
    }

    #[test]
    fn rejects_noncanonical_residue() {
        assert_eq!(
            exact_centered_base_extend_u128(&[5, 0], &[5, 7], &[11, 13]),
            Err(BaseExtensionError::NonCanonicalResidue)
        );
    }

    #[test]
    fn rejects_non_coprime_source_and_target() {
        assert_eq!(
            exact_centered_base_extend_u128(&[1, 2], &[5, 7], &[7, 11]),
            Err(BaseExtensionError::NonCoprimeBasis)
        );
    }

    #[test]
    fn rejects_source_product_overflow() {
        let source = [u64::MAX, u64::MAX - 2, 7];
        let residues = [0, 0, 0];
        assert_eq!(
            exact_centered_base_extend_u128(&residues, &source, &[11]),
            Err(BaseExtensionError::ProductOverflow)
        );
    }
}
