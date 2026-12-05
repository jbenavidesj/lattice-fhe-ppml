//! Single-file Rust Playground harness for integrated module-level tests.

//! Copy this entire file into Rust Playground, select Test and Release, and run.

//! This checks the four source modules together; it does not run Cargo itself.



mod asymred {
//! Scalar reference implementation of AsymRed for w = 54 or 55.
//!
//! The unchecked kernel assumes the invariants documented in docs/asymred_proof.md.
//! It is a correctness reference, not a constant-time certification.

/// Canonical reduction of z modulo q using q = 2^w - delta.
///
/// Returns None if the public parameters or input interval are invalid.
pub fn asym_red(z: u128, q: u64, delta: u64, w: u32) -> Option<u64> {
    if !(w == 54 || w == 55) || q == 0 || delta == 0 {
        return None;
    }
    // The two-fold reduction proof requires delta <= 2^(floor(w/2)) - 1.
    // Reject out-of-proof parameters before evaluating the modulus identity.
    let delta_max = (1u64 << (w / 2)) - 1;
    if delta > delta_max {
        return None;
    }
    let b = 1u128 << w;
    if q as u128 != b - delta as u128 {
        return None;
    }
    if z > (q as u128 - 1) * (q as u128 - 1) {
        return None;
    }
    Some(asym_red_unchecked(z, q, delta, w))
}

/// Hot scalar kernel. Preconditions:
/// - w is 54 or 55;
/// - q = 2^w - delta and 1 <= delta <= 2^(floor(w/2))-1;
/// - 0 <= z <= (q-1)^2.
///
/// The result is in [0,q-1] and congruent to z modulo q.
#[inline]
fn asym_red_unchecked(z: u128, q: u64, delta: u64, w: u32) -> u64 {
    let mask_w = (1u128 << w) - 1;
    let z_h = z >> w;
    let z_l = z & mask_w;

    let t1 = z_h * delta as u128 + z_l;
    let t1_h = t1 >> w;
    let t1_l = t1 & mask_w;

    let t2 = (t1_h * delta as u128 + t1_l) as u64;

    // The proof establishes t2 < 2q < 2^56, so both casts and this
    // signed subtraction are representable for w in {54,55}.
    let d = (t2 as i64) - (q as i64);
    let negative_mask = (d >> 63) as u64; // all ones iff t2 < q
    t2 - (q & !negative_mask)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODULI: [(u32, u64, u64); 4] = [
        (55, 36_028_797_002_170_369, 16_793_599),
        (55, 36_028_796_951_838_721, 67_125_247),
        (54, 18_014_398_508_400_641, 1_081_343),
        (54, 18_014_398_507_892_737, 1_589_247),
    ];

    fn splitmix64(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    #[test]
    fn parameter_identity_and_domain_are_checked() {
        let (_, q, delta) = MODULI[0];
        assert!(asym_red(0, q, delta, 55).is_some());
        assert!(asym_red((q as u128).pow(2), q, delta, 55).is_none());
        assert!(asym_red(0, q, delta + 1, 55).is_none());
        assert!(asym_red(0, q, delta, 53).is_none());
    }

    #[test]
    fn rejects_delta_outside_proof_bound() {
        let w = 54;
        let delta = 1u64 << 28;
        let q = (1u64 << w) - delta;
        let z = (q as u128 - 1) * (q as u128 - 1);
        assert!(asym_red(z, q, delta, w).is_none());
    }

    #[test]
    fn maximum_delta_and_upper_input_boundary() {
        for w in [54u32, 55u32] {
            let delta = (1u64 << (w / 2)) - 1;
            let q = (1u64 << w) - delta;
            let max_z = (q as u128 - 1) * (q as u128 - 1);
            let got = asym_red(max_z, q, delta, w).unwrap();
            assert_eq!(got as u128, max_z % q as u128);
            assert!(got < q);
        }
    }

    #[test]
    fn boundaries_and_neighbours() {
        for &(w, q, delta) in &MODULI {
            let q128 = q as u128;
            let max_z = (q128 - 1) * (q128 - 1);
            let mut values = vec![0, 1, q128 - 1, q128, q128 + 1, max_z];
            for j in 0..=16u128 {
                for base in [q128, 2 * q128, 3 * q128, (1u128 << w), (1u128 << (2*w))] {
                    for z in [base.saturating_sub(j), base + j] {
                        if z <= max_z { values.push(z); }
                    }
                }
            }
            for z in values {
                let got = asym_red(z, q, delta, w).unwrap();
                assert_eq!(got as u128, z % q128, "w={w}, q={q}, z={z}");
                assert!(got < q);
            }
        }
    }

    #[test]
    fn deterministic_randomized_reference_comparison() {
        for &(w, q, delta) in &MODULI {
            let max_z = (q as u128 - 1) * (q as u128 - 1);
            let mut seed = q ^ ((w as u64) << 56) ^ delta;
            for _ in 0..100_000 {
                let hi = splitmix64(&mut seed) as u128;
                let lo = splitmix64(&mut seed) as u128;
                let z = ((hi << 64) | lo) % (max_z + 1);
                let got = asym_red(z, q, delta, w).unwrap();
                assert_eq!(got as u128, z % q as u128, "w={w}, q={q}, z={z}");
            }
        }
    }
}
}

mod arithmetic_reference {
//! Exact-integer reference arithmetic for the doctoral BFV groundwork.
//!
//! This module is NOT a BFV implementation. It provides scalar polynomial
//! evaluation and negacyclic polynomial multiplication over signed integers,
//! for deterministic reference testing before modular encryption is added.

/// Evaluate a univariate integer polynomial with Horner's rule.
/// Coefficients are supplied in ascending degree order.
/// Returns None if the exact result overflows i128.
pub fn evaluate_integer_polynomial(
    coefficients: &[i128],
    x: i128,
) -> Option<i128> {
    let (&last, rest) = coefficients.split_last()?;
    let mut acc = last;
    for &coefficient in rest.iter().rev() {
        acc = acc.checked_mul(x)?.checked_add(coefficient)?;
    }
    Some(acc)
}

/// Multiply two length-N polynomials in Z[X]/(X^N + 1).
/// Coefficients are in ascending degree order. Terms of degree >= N are
/// folded with X^N = -1. Returns None for invalid shapes or i128 overflow.
pub fn negacyclic_multiply(
    lhs: &[i128],
    rhs: &[i128],
) -> Option<Vec<i128>> {
    if lhs.is_empty() || lhs.len() != rhs.len() {
        return None;
    }

    let n = lhs.len();
    let mut out = vec![0i128; n];

    for (i, &a) in lhs.iter().enumerate() {
        for (j, &b) in rhs.iter().enumerate() {
            let product = a.checked_mul(b)?;
            let degree = i + j;
            let index = degree % n;
            let folded = if (degree / n) % 2 == 0 {
                product
            } else {
                product.checked_neg()?
            };
            out[index] = out[index].checked_add(folded)?;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cubic_horner_matches_direct_integer_evaluation_on_domain() {
        let patterns: [[i128; 4]; 5] = [
            [10, 10, 10, 10],
            [10, -10, 10, -10],
            [0, 0, 0, 0],
            [0, 0, 0, 10],
            [7, 0, -3, 0],
        ];

        for coefficients in patterns {
            for x in -10i128..=10 {
                let horner =
                    evaluate_integer_polynomial(&coefficients, x).unwrap();
                let mut direct = 0i128;
                let mut power = 1i128;
                for &coefficient in &coefficients {
                    direct = direct.checked_add(
                        coefficient.checked_mul(power).unwrap()
                    ).unwrap();
                    power = power.checked_mul(x).unwrap();
                }
                assert_eq!(horner, direct, "x={x}, coefficients={coefficients:?}");
            }
        }
    }

    #[test]
    fn cubic_reference_values_and_sign_boundaries() {
        let positive = [10, 10, 10, 10];
        let alternating = [10, -10, 10, -10];

        for (x, expected) in [
            (-10, -9090),
            (-1, 0),
            (0, 10),
            (1, 40),
            (10, 11110),
        ] {
            assert_eq!(
                evaluate_integer_polynomial(&positive, x),
                Some(expected)
            );
        }

        assert_eq!(evaluate_integer_polynomial(&alternating, 10), Some(-9090));
        assert_eq!(evaluate_integer_polynomial(&alternating, -10), Some(11110));
    }

    #[test]
    fn negacyclic_reference_product_n4() {
        let a = [1, 2, 3, 4];
        let b = [5, 6, 7, 8];
        assert_eq!(
            negacyclic_multiply(&a, &b),
            Some(vec![-56, -36, 2, 60])
        );
    }

    #[test]
    fn negacyclic_structural_identities() {
        assert_eq!(
            negacyclic_multiply(&[0, 0, 0, 1], &[0, 1, 0, 0]),
            Some(vec![-1, 0, 0, 0])
        );

        let p = [3, -2, 5, 7];
        assert_eq!(negacyclic_multiply(&[1, 0, 0, 0], &p), Some(p.to_vec()));
        assert_eq!(negacyclic_multiply(&[0; 4], &p), Some(vec![0; 4]));
    }

    #[test]
    fn negacyclic_multiplication_is_commutative() {
        let a = [2, -3, 5, 1];
        let b = [-4, 6, 0, 7];
        assert_eq!(
            negacyclic_multiply(&a, &b),
            negacyclic_multiply(&b, &a)
        );
    }

    #[test]
    fn rejects_invalid_shapes_and_checked_overflow() {
        assert_eq!(negacyclic_multiply(&[], &[]), None);
        assert_eq!(negacyclic_multiply(&[1, 2], &[1]), None);
        assert_eq!(
            evaluate_integer_polynomial(&[i128::MAX, 1], 2),
            None
        );
        assert_eq!(
            negacyclic_multiply(&[i128::MAX, 0], &[2, 0]),
            None
        );
    }
}
}

mod polynomial {
//! Exact-integer polynomial operations for the doctoral BFV groundwork.
//!
//! Coefficients are stored in ascending degree order. This module operates
//! over signed integers and is not a modular-arithmetic or BFV implementation.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolynomialError {
    EmptyPolynomial,
    LengthMismatch,
    ArithmeticOverflow,
}

/// A fixed-length polynomial with coefficients in ascending degree order.
///
/// The length is the ring dimension N. Trailing zero coefficients are
/// preserved because the intended ring dimension is part of the value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Polynomial {
    coefficients: Vec<i128>,
}

impl Polynomial {
    /// Construct a polynomial. Empty coefficient vectors are rejected.
    pub fn new(coefficients: Vec<i128>) -> Result<Self, PolynomialError> {
        if coefficients.is_empty() {
            return Err(PolynomialError::EmptyPolynomial);
        }
        Ok(Self { coefficients })
    }

    /// Return the coefficients in ascending degree order.
    pub fn coefficients(&self) -> &[i128] {
        &self.coefficients
    }

    /// Return the fixed polynomial length (the ring dimension N).
    pub fn len(&self) -> usize {
        self.coefficients.len()
    }

    pub fn is_empty(&self) -> bool {
        false
    }

    /// Add two polynomials of the same length over the integers.
    pub fn add(&self, rhs: &Self) -> Result<Self, PolynomialError> {
        self.zip_map(rhs, i128::checked_add)
    }

    /// Subtract two polynomials of the same length over the integers.
    pub fn sub(&self, rhs: &Self) -> Result<Self, PolynomialError> {
        self.zip_map(rhs, i128::checked_sub)
    }

    /// Multiply in Z[X]/(X^N + 1), using X^N = -1.
    ///
    /// This is exact signed-integer ring multiplication, not reduction
    /// modulo a coefficient modulus. Any i128 overflow is reported.
    pub fn negacyclic_mul(&self, rhs: &Self) -> Result<Self, PolynomialError> {
        if self.len() != rhs.len() {
            return Err(PolynomialError::LengthMismatch);
        }

        let n = self.len();
        let mut output = vec![0i128; n];

        for (i, &a) in self.coefficients.iter().enumerate() {
            for (j, &b) in rhs.coefficients.iter().enumerate() {
                let product = a
                    .checked_mul(b)
                    .ok_or(PolynomialError::ArithmeticOverflow)?;
                let degree = i
                    .checked_add(j)
                    .ok_or(PolynomialError::ArithmeticOverflow)?;
                let index = degree % n;
                let folded = if (degree / n) % 2 == 0 {
                    product
                } else {
                    product
                        .checked_neg()
                        .ok_or(PolynomialError::ArithmeticOverflow)?
                };
                output[index] = output[index]
                    .checked_add(folded)
                    .ok_or(PolynomialError::ArithmeticOverflow)?;
            }
        }

        Self::new(output)
    }

    fn zip_map<F>(&self, rhs: &Self, operation: F) -> Result<Self, PolynomialError>
    where
        F: Fn(i128, i128) -> Option<i128>,
    {
        if self.len() != rhs.len() {
            return Err(PolynomialError::LengthMismatch);
        }

        let mut output = Vec::with_capacity(self.len());
        for (&a, &b) in self.coefficients.iter().zip(&rhs.coefficients) {
            output.push(operation(a, b).ok_or(PolynomialError::ArithmeticOverflow)?);
        }
        Self::new(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs_and_preserves_fixed_dimension() {
        let p = Polynomial::new(vec![1, 0, 0, 0]).unwrap();
        assert_eq!(p.len(), 4);
        assert_eq!(p.coefficients(), &[1, 0, 0, 0]);
        assert!(Polynomial::new(vec![]).is_err());
    }

    #[test]
    fn addition_and_subtraction_are_exact() {
        let a = Polynomial::new(vec![1, -2, 3, 4]).unwrap();
        let b = Polynomial::new(vec![5, 6, -7, 8]).unwrap();

        assert_eq!(a.add(&b).unwrap().coefficients(), &[6, 4, -4, 12]);
        assert_eq!(a.sub(&b).unwrap().coefficients(), &[-4, -8, 10, -4]);
    }

    #[test]
    fn negacyclic_product_matches_reference_vector() {
        let a = Polynomial::new(vec![1, 2, 3, 4]).unwrap();
        let b = Polynomial::new(vec![5, 6, 7, 8]).unwrap();

        assert_eq!(
            a.negacyclic_mul(&b).unwrap().coefficients(),
            &[-56, -36, 2, 60]
        );
    }

    #[test]
    fn negacyclic_wrap_uses_negative_sign() {
        let x_cubed = Polynomial::new(vec![0, 0, 0, 1]).unwrap();
        let x = Polynomial::new(vec![0, 1, 0, 0]).unwrap();

        assert_eq!(
            x_cubed.negacyclic_mul(&x).unwrap().coefficients(),
            &[-1, 0, 0, 0]
        );
    }

    #[test]
    fn rejects_dimension_mismatch() {
        let a = Polynomial::new(vec![1, 2, 3, 4]).unwrap();
        let b = Polynomial::new(vec![1, 2]).unwrap();

        assert_eq!(a.add(&b), Err(PolynomialError::LengthMismatch));
        assert_eq!(a.sub(&b), Err(PolynomialError::LengthMismatch));
        assert_eq!(
            a.negacyclic_mul(&b),
            Err(PolynomialError::LengthMismatch)
        );
    }

    #[test]
    fn reports_checked_arithmetic_overflow() {
        let large = Polynomial::new(vec![i128::MAX, 0]).unwrap();
        let two = Polynomial::new(vec![2, 0]).unwrap();

        assert_eq!(
            large.add(&two),
            Err(PolynomialError::ArithmeticOverflow)
        );
        assert_eq!(
            large.negacyclic_mul(&two),
            Err(PolynomialError::ArithmeticOverflow)
        );
    }

    #[test]
    fn multiplication_is_commutative_for_test_vectors() {
        let a = Polynomial::new(vec![2, -3, 5, 1]).unwrap();
        let b = Polynomial::new(vec![-4, 6, 0, 7]).unwrap();

        assert_eq!(a.negacyclic_mul(&b), b.negacyclic_mul(&a));
    }
}
}

mod modular_polynomial {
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
        if a == 0 { 0 } else { self.value - a }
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
    pub fn from_residues(
        modulus: Modulus,
        coefficients: Vec<u64>,
    ) -> Result<Self, ModularError> {
        if coefficients.is_empty() {
            return Err(ModularError::EmptyPolynomial);
        }
        if coefficients.iter().any(|&c| c >= modulus.value) {
            return Err(ModularError::NonCanonicalCoefficient);
        }
        Ok(Self { modulus, coefficients })
    }

    /// Maps signed integer coefficients to canonical residues modulo m.
    pub fn from_signed(
        modulus: Modulus,
        coefficients: &[i128],
    ) -> Result<Self, ModularError> {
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
        let coefficients = self.coefficients
            .iter()
            .zip(&rhs.coefficients)
            .map(|(&a, &b)| self.modulus.add(a, b))
            .collect();
        Ok(Self { modulus: self.modulus, coefficients })
    }

    pub fn sub(&self, rhs: &Self) -> Result<Self, ModularError> {
        self.check_compatible(rhs)?;
        let coefficients = self.coefficients
            .iter()
            .zip(&rhs.coefficients)
            .map(|(&a, &b)| self.modulus.sub(a, b))
            .collect();
        Ok(Self { modulus: self.modulus, coefficients })
    }

    pub fn neg(&self) -> Self {
        let coefficients = self.coefficients
            .iter()
            .map(|&a| self.modulus.neg(a))
            .collect();
        Self { modulus: self.modulus, coefficients }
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

        Ok(Self { modulus: self.modulus, coefficients: out })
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
        assert_eq!(x3.negacyclic_mul(&x).unwrap().coefficients(), &[16, 0, 0, 0]);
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
        let plaintext = ModPolynomial::from_residues(
            Modulus::plaintext(17).unwrap(),
            vec![1, 2],
        ).unwrap();

        assert_eq!(a.add(&short), Err(ModularError::DimensionMismatch));
        assert_eq!(a.add(&other_modulus), Err(ModularError::ModulusMismatch));
        assert_eq!(a.add(&plaintext), Err(ModularError::DomainMismatch));
    }

    #[test]
    fn supports_products_near_u64_modulus_limit() {
        let m = u64::MAX;
        let a = ModPolynomial::from_residues(
            ring(m),
            vec![m - 1, m - 2, 1],
        ).unwrap();
        let b = ModPolynomial::from_residues(
            ring(m),
            vec![m - 1, 2, m - 3],
        ).unwrap();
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

}
