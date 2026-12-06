//! Correctness-first arithmetic in Z_m[X]/(X^N + 1).
//!
//! This module is a generic modular reference layer. It is not a BFV
//! implementation, does not select cryptographic parameters, and does not
//! use AsymRed or an NTT backend.

use core::fmt;

/// Identifies the role of a modular ring context.
///
/// The arithmetic is shared, but plaintext and ciphertext contexts cannot be
/// mixed accidentally.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RingDomain {
    Generic,
    Plaintext,
    Ciphertext,
}

/// A validated coefficient modulus and its semantic domain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Modulus {
    value: u64,
    domain: RingDomain,
}

impl Modulus {
    pub fn new(value: u64, domain: RingDomain) -> Result<Self, ModularError> {
        if value < 2 {
            return Err(ModularError::InvalidModulus);
        }
        Ok(Self { value, domain })
    }

    pub fn generic(value: u64) -> Result<Self, ModularError> {
        Self::new(value, RingDomain::Generic)
    }

    pub fn plaintext(value: u64) -> Result<Self, ModularError> {
        Self::new(value, RingDomain::Plaintext)
    }

    pub fn ciphertext(value: u64) -> Result<Self, ModularError> {
        Self::new(value, RingDomain::Ciphertext)
    }

    pub fn value(self) -> u64 {
        self.value
    }

    pub fn domain(self) -> RingDomain {
        self.domain
    }

    fn add(self, a: u64, b: u64) -> u64 {
        ((a as u128 + b as u128) % self.value as u128) as u64
    }

    fn sub(self, a: u64, b: u64) -> u64 {
        if a >= b {
            a - b
        } else {
            self.value - (b - a)
        }
    }

    fn neg(self, a: u64) -> u64 {
        if a == 0 {
            0
        } else {
            self.value - a
        }
    }

    fn mul(self, a: u64, b: u64) -> u64 {
        ((a as u128 * b as u128) % self.value as u128) as u64
    }
}

/// Errors returned by modular polynomial constructors and operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModularError {
    InvalidModulus,
    EmptyPolynomial,
    NonCanonicalCoefficient,
    DimensionMismatch,
    ModulusMismatch,
    DomainMismatch,
}

impl fmt::Display for ModularError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidModulus => write!(f, "modulus must be at least 2"),
            Self::EmptyPolynomial => write!(f, "polynomial dimension must be nonzero"),
            Self::NonCanonicalCoefficient => {
                write!(f, "coefficient is not a canonical residue")
            }
            Self::DimensionMismatch => write!(f, "polynomial dimensions do not match"),
            Self::ModulusMismatch => write!(f, "coefficient moduli do not match"),
            Self::DomainMismatch => write!(f, "ring domains do not match"),
        }
    }
}

/// A fixed-dimension element of Z_m[X]/(X^N + 1).
///
/// Coefficients are stored in ascending degree order and always remain in
/// [0, m-1]. Trailing zero coefficients are preserved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModPolynomial {
    modulus: Modulus,
    coefficients: Vec<u64>,
}

impl ModPolynomial {
    /// Constructs a polynomial from canonical residues without normalizing
    /// them. Rejects empty vectors and residues greater than or equal to m.
    pub fn from_residues(modulus: Modulus, coefficients: Vec<u64>) -> Result<Self, ModularError> {
        if coefficients.is_empty() {
            return Err(ModularError::EmptyPolynomial);
        }
        if coefficients.iter().any(|&c| c >= modulus.value) {
            return Err(ModularError::NonCanonicalCoefficient);
        }
        Ok(Self {
            modulus,
            coefficients,
        })
    }

    /// Maps signed integer coefficients to canonical residues modulo m.
    pub fn from_signed(modulus: Modulus, coefficients: &[i128]) -> Result<Self, ModularError> {
        if coefficients.is_empty() {
            return Err(ModularError::EmptyPolynomial);
        }
        let m = modulus.value as i128;
        let residues = coefficients
            .iter()
            .map(|&c| c.rem_euclid(m) as u64)
            .collect();
        Self::from_residues(modulus, residues)
    }

    pub fn modulus(&self) -> Modulus {
        self.modulus
    }

    pub fn dimension(&self) -> usize {
        self.coefficients.len()
    }

    pub fn coefficients(&self) -> &[u64] {
        &self.coefficients
    }

    /// Returns the centered representative of each coefficient.
    ///
    /// Uses the centered interval [-floor(m/2), floor((m-1)/2)].
    /// Thus, for even m, the midpoint m/2 is represented as -m/2.
    pub fn centered_coefficients(&self) -> Vec<i128> {
        let m = self.modulus.value as u128;
        self.coefficients
            .iter()
            .map(|&c| {
                let c128 = c as u128;
                if c128 * 2 >= m {
                    c as i128 - self.modulus.value as i128
                } else {
                    c as i128
                }
            })
            .collect()
    }

    fn check_compatible(&self, rhs: &Self) -> Result<(), ModularError> {
        if self.coefficients.len() != rhs.coefficients.len() {
            return Err(ModularError::DimensionMismatch);
        }
        if self.modulus.value != rhs.modulus.value {
            return Err(ModularError::ModulusMismatch);
        }
        if self.modulus.domain != rhs.modulus.domain {
            return Err(ModularError::DomainMismatch);
        }
        Ok(())
    }

    pub fn add(&self, rhs: &Self) -> Result<Self, ModularError> {
        self.check_compatible(rhs)?;
        let coefficients = self
            .coefficients
            .iter()
            .zip(&rhs.coefficients)
            .map(|(&a, &b)| self.modulus.add(a, b))
            .collect();
        Ok(Self {
            modulus: self.modulus,
            coefficients,
        })
    }

    pub fn sub(&self, rhs: &Self) -> Result<Self, ModularError> {
        self.check_compatible(rhs)?;
        let coefficients = self
            .coefficients
            .iter()
            .zip(&rhs.coefficients)
            .map(|(&a, &b)| self.modulus.sub(a, b))
            .collect();
        Ok(Self {
            modulus: self.modulus,
            coefficients,
        })
    }

    pub fn neg(&self) -> Self {
        let coefficients = self
            .coefficients
            .iter()
            .map(|&a| self.modulus.neg(a))
            .collect();
        Self {
            modulus: self.modulus,
            coefficients,
        }
    }

    /// Reference negacyclic convolution using X^N = -1.
    ///
    /// Each product and accumulator update is reduced immediately, so no
    /// sum of N unreduced products can overflow a machine integer.
    pub fn negacyclic_mul(&self, rhs: &Self) -> Result<Self, ModularError> {
        self.check_compatible(rhs)?;
        let n = self.coefficients.len();
        let mut out = vec![0u64; n];

        for (i, &a) in self.coefficients.iter().enumerate() {
            for (j, &b) in rhs.coefficients.iter().enumerate() {
                let degree = i + j;
                let index = degree % n;
                let product = self.modulus.mul(a, b);
                out[index] = if degree >= n {
                    self.modulus.sub(out[index], product)
                } else {
                    self.modulus.add(out[index], product)
                };
            }
        }

        Ok(Self {
            modulus: self.modulus,
            coefficients: out,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(m: u64) -> Modulus {
        Modulus::generic(m).unwrap()
    }

    #[test]
    fn rejects_invalid_modulus_and_empty_polynomial() {
        assert_eq!(Modulus::generic(0), Err(ModularError::InvalidModulus));
        assert_eq!(Modulus::generic(1), Err(ModularError::InvalidModulus));
        assert_eq!(
            ModPolynomial::from_residues(ring(17), vec![]),
            Err(ModularError::EmptyPolynomial)
        );
    }

    #[test]
    fn rejects_noncanonical_residues() {
        assert_eq!(
            ModPolynomial::from_residues(ring(17), vec![0, 17]),
            Err(ModularError::NonCanonicalCoefficient)
        );
    }

    #[test]
    fn signed_encoding_and_centered_decoding_are_explicit() {
        let p = ModPolynomial::from_signed(ring(17), &[-18, -1, 0, 1, 18]).unwrap();
        assert_eq!(p.coefficients(), &[16, 16, 0, 1, 1]);
        assert_eq!(p.centered_coefficients(), &[-1, -1, 0, 1, 1]);

        let even = ModPolynomial::from_residues(ring(16), vec![8, 9]).unwrap();
        assert_eq!(even.centered_coefficients(), &[-8, -7]);
    }

    #[test]
    fn addition_and_subtraction_are_canonical() {
        let a = ModPolynomial::from_residues(ring(17), vec![16, 3, 0]).unwrap();
        let b = ModPolynomial::from_residues(ring(17), vec![2, 5, 0]).unwrap();
        assert_eq!(a.add(&b).unwrap().coefficients(), &[1, 8, 0]);
        assert_eq!(a.sub(&b).unwrap().coefficients(), &[14, 15, 0]);
        assert_eq!(a.sub(&a).unwrap().coefficients(), &[0, 0, 0]);
    }

    #[test]
    fn negation_is_additive_inverse() {
        let a = ModPolynomial::from_residues(ring(19), vec![0, 1, 18, 7]).unwrap();
        assert_eq!(a.neg().coefficients(), &[0, 18, 1, 12]);
        assert_eq!(a.add(&a.neg()).unwrap().coefficients(), &[0, 0, 0, 0]);
    }

    #[test]
    fn negacyclic_product_matches_hand_computed_reference() {
        let a = ModPolynomial::from_signed(ring(101), &[1, 2, 3, 4]).unwrap();
        let b = ModPolynomial::from_signed(ring(101), &[5, 6, 7, 8]).unwrap();
        // Integer reference: [-56, -36, 2, 60], reduced modulo 101.
        assert_eq!(
            a.negacyclic_mul(&b).unwrap().coefficients(),
            &[45, 65, 2, 60]
        );
    }

    #[test]
    fn x_to_n_equals_minus_one() {
        let x3 = ModPolynomial::from_residues(ring(17), vec![0, 0, 0, 1]).unwrap();
        let x = ModPolynomial::from_residues(ring(17), vec![0, 1, 0, 0]).unwrap();
        assert_eq!(
            x3.negacyclic_mul(&x).unwrap().coefficients(),
            &[16, 0, 0, 0]
        );
    }

    #[test]
    fn multiplication_by_zero_and_one() {
        let a = ModPolynomial::from_residues(ring(23), vec![3, 0, 7, 11]).unwrap();
        let zero = ModPolynomial::from_residues(ring(23), vec![0; 4]).unwrap();
        let one = ModPolynomial::from_residues(ring(23), vec![1, 0, 0, 0]).unwrap();
        assert_eq!(a.negacyclic_mul(&zero).unwrap().coefficients(), &[0; 4]);
        assert_eq!(a.negacyclic_mul(&one).unwrap(), a);
    }

    #[test]
    fn rejects_dimension_modulus_and_domain_mismatches() {
        let a = ModPolynomial::from_residues(ring(17), vec![1, 2]).unwrap();
        let short = ModPolynomial::from_residues(ring(17), vec![1]).unwrap();
        let other_modulus = ModPolynomial::from_residues(ring(19), vec![1, 2]).unwrap();
        let plaintext =
            ModPolynomial::from_residues(Modulus::plaintext(17).unwrap(), vec![1, 2]).unwrap();

        assert_eq!(a.add(&short), Err(ModularError::DimensionMismatch));
        assert_eq!(a.add(&other_modulus), Err(ModularError::ModulusMismatch));
        assert_eq!(a.add(&plaintext), Err(ModularError::DomainMismatch));
    }

    #[test]
    fn supports_products_near_u64_modulus_limit() {
        let m = u64::MAX;
        let a = ModPolynomial::from_residues(ring(m), vec![m - 1, m - 2, 1]).unwrap();
        let b = ModPolynomial::from_residues(ring(m), vec![m - 1, 2, m - 3]).unwrap();
        let product = a.negacyclic_mul(&b).unwrap();
        assert!(product.coefficients().iter().all(|&c| c < m));
    }

    #[test]
    fn multiplication_is_commutative_for_test_vectors() {
        let a = ModPolynomial::from_signed(ring(97), &[4, -2, 9, 1, 7]).unwrap();
        let b = ModPolynomial::from_signed(ring(97), &[-3, 8, 0, 5, 2]).unwrap();
        assert_eq!(a.negacyclic_mul(&b).unwrap(), b.negacyclic_mul(&a).unwrap());
    }
}
