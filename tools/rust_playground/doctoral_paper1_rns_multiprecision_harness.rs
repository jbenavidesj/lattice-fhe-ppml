// Rust Playground harness for doctoral thesis Paper 1 only.
// Paste into https://play.rust-lang.org/ and select Test.
// Includes independent 155-bit CRT golden vectors and deterministic
// boundary/random signed-integer vectors.

mod big_uint32 {
//! Minimal unsigned multi-precision integer for the doctoral Paper 1
//! exact RNS reference path.
//!
//! Representation: little-endian base-2^32 limbs. This is a correctness
//! reference, not constant-time or production cryptographic code.

use core::cmp::Ordering;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BigUint32 {
    limbs: Vec<u32>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BigUint32Error {
    SubtractionUnderflow,
}

impl BigUint32 {
    pub fn zero() -> Self {
        Self { limbs: Vec::new() }
    }

    pub fn from_u64(value: u64) -> Self {
        if value == 0 {
            return Self::zero();
        }
        let lo = value as u32;
        let hi = (value >> 32) as u32;
        let mut limbs = vec![lo];
        if hi != 0 {
            limbs.push(hi);
        }
        Self { limbs }
    }

    pub fn limbs(&self) -> &[u32] {
        &self.limbs
    }

    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }

    fn normalize(&mut self) {
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    pub fn cmp_mag(&self, other: &Self) -> Ordering {
        match self.limbs.len().cmp(&other.limbs.len()) {
            Ordering::Equal => {
                for (a, b) in self.limbs.iter().rev().zip(other.limbs.iter().rev()) {
                    match a.cmp(b) {
                        Ordering::Equal => {}
                        non_equal => return non_equal,
                    }
                }
                Ordering::Equal
            }
            non_equal => non_equal,
        }
    }

    pub fn add_assign(&mut self, other: &Self) {
        let n = self.limbs.len().max(other.limbs.len());
        self.limbs.resize(n, 0);
        let mut carry = 0u64;

        for i in 0..n {
            let a = self.limbs[i] as u64;
            let b = other.limbs.get(i).copied().unwrap_or(0) as u64;
            let sum = a + b + carry;
            self.limbs[i] = sum as u32;
            carry = sum >> 32;
        }

        if carry != 0 {
            self.limbs.push(carry as u32);
        }
        self.normalize();
    }

    pub fn sub_assign(&mut self, other: &Self) -> Result<(), BigUint32Error> {
        if self.cmp_mag(other) == Ordering::Less {
            return Err(BigUint32Error::SubtractionUnderflow);
        }

        let mut borrow = 0u64;
        for i in 0..self.limbs.len() {
            let a = self.limbs[i] as u64;
            let b = other.limbs.get(i).copied().unwrap_or(0) as u64;
            let subtrahend = b + borrow;

            if a >= subtrahend {
                self.limbs[i] = (a - subtrahend) as u32;
                borrow = 0;
            } else {
                self.limbs[i] = ((1u64 << 32) + a - subtrahend) as u32;
                borrow = 1;
            }
        }

        debug_assert_eq!(borrow, 0);
        self.normalize();
        Ok(())
    }

    /// Multiply by an arbitrary u64 factor, preserving the exact result.
    pub fn mul_u64_assign(&mut self, factor: u64) {
        if factor == 0 || self.is_zero() {
            self.limbs.clear();
            return;
        }
        if factor == 1 {
            return;
        }

        let mut carry = 0u128;
        for limb in &mut self.limbs {
            let product = (*limb as u128) * (factor as u128) + carry;
            *limb = product as u32;
            carry = product >> 32;
        }

        while carry != 0 {
            self.limbs.push(carry as u32);
            carry >>= 32;
        }
        self.normalize();
    }

    pub fn div2_assign(&mut self) {
        let mut carry = 0u32;
        for limb in self.limbs.iter_mut().rev() {
            let next_carry = *limb & 1;
            *limb = (*limb >> 1) | (carry << 31);
            carry = next_carry;
        }
        self.normalize();
    }

    /// Exact remainder modulo a positive u64 modulus.
    pub fn rem_u64(&self, modulus: u64) -> Option<u64> {
        if modulus == 0 {
            return None;
        }
        let mut rem = 0u128;
        for limb in self.limbs.iter().rev() {
            rem = ((rem << 32) | (*limb as u128)) % (modulus as u128);
        }
        Some(rem as u64)
    }

    /// Construct the exact product of positive u64 factors.
    pub fn product_u64(factors: &[u64]) -> Option<Self> {
        let mut out = Self::from_u64(1);
        for &factor in factors {
            if factor == 0 {
                return None;
            }
            out.mul_u64_assign(factor);
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::{BigUint32, BigUint32Error};
    use core::cmp::Ordering;

    #[test]
    fn zero_and_normalization() {
        let z = BigUint32::zero();
        assert!(z.is_zero());
        assert_eq!(BigUint32::from_u64(0).limbs(), &[]);
        assert_eq!(BigUint32::from_u64(0x1_0000_0000).limbs(), &[0, 1]);
    }

    #[test]
    fn comparison_uses_length_then_high_limbs() {
        let a = BigUint32::from_u64(0x1_0000_0000);
        let b = BigUint32::from_u64(u32::MAX as u64);
        assert_eq!(a.cmp_mag(&b), Ordering::Greater);
        assert_eq!(a.cmp_mag(&a.clone()), Ordering::Equal);
    }

    #[test]
    fn addition_propagates_carry_across_limbs() {
        let mut a = BigUint32 { limbs: vec![u32::MAX, u32::MAX] };
        a.add_assign(&BigUint32::from_u64(1));
        assert_eq!(a.limbs(), &[0, 0, 1]);
    }

    #[test]
    fn subtraction_propagates_borrow_across_limbs() {
        let mut a = BigUint32 { limbs: vec![0, 0, 1] };
        a.sub_assign(&BigUint32::from_u64(1)).unwrap();
        assert_eq!(a.limbs(), &[u32::MAX, u32::MAX]);
    }

    #[test]
    fn subtraction_rejects_underflow() {
        let mut a = BigUint32::from_u64(4);
        assert_eq!(
            a.sub_assign(&BigUint32::from_u64(5)),
            Err(BigUint32Error::SubtractionUnderflow)
        );
        assert_eq!(a, BigUint32::from_u64(4));
    }

    #[test]
    fn multiplication_by_u64_crosses_multiple_limbs() {
        let mut a = BigUint32::from_u64(u32::MAX as u64);
        a.mul_u64_assign(u32::MAX as u64);
        assert_eq!(a.limbs(), &[1, u32::MAX - 1]);
    }

    #[test]
    fn multiplication_by_zero_clears_value() {
        let mut a = BigUint32::from_u64(u64::MAX);
        a.mul_u64_assign(0);
        assert!(a.is_zero());
    }

    #[test]
    fn division_by_two_propagates_high_bit() {
        let mut a = BigUint32 { limbs: vec![0, 1] };
        a.div2_assign();
        assert_eq!(a, BigUint32::from_u64(1u64 << 31));
    }

    #[test]
    fn remainder_handles_moduli_near_u64_max() {
        let a = BigUint32::from_u64(u64::MAX);
        assert_eq!(a.rem_u64(u64::MAX), Some(0));
        assert_eq!(a.rem_u64(97), Some(u64::MAX % 97));
        assert_eq!(a.rem_u64(0), None);
    }

    #[test]
    fn product_exceeds_u128_without_truncation() {
        let factors = [u64::MAX, u64::MAX, u64::MAX];
        let product = BigUint32::product_u64(&factors).unwrap();
        assert!(product.limbs().len() > 4);
        assert_eq!(product.rem_u64(65537), Some(
            factors.iter().fold(1u128, |acc, x| (acc * (*x as u128)) % 65537) as u64
        ));
    }
}

}

mod rns_multiprecision_base_extension {
//! Exact multi-precision centered RNS base extension for doctoral Paper 1.
//!
//! Uses BigUint32 as an arbitrary-width reference accumulator. This is a
//! correctness implementation, not constant-time or production crypto code.

use crate::big_uint32::BigUint32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MultiPrecisionBaseExtensionError {
    EmptySourceBasis,
    InvalidModulus,
    SourceModulusTooLarge,
    NonCoprimeSourceBasis,
    WrongResidueCount,
    NonCanonicalResidue,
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

fn validate_source_basis(source: &[u64]) -> Result<(), MultiPrecisionBaseExtensionError> {
    if source.is_empty() {
        return Err(MultiPrecisionBaseExtensionError::EmptySourceBasis);
    }
    if source.iter().any(|&q| q < 2) {
        return Err(MultiPrecisionBaseExtensionError::InvalidModulus);
    }
    // The extended-Euclid implementation below uses signed i128 coefficients.
    // Restricting q to i64::MAX keeps its intermediate coefficient products safe.
    if source.iter().any(|&q| q > i64::MAX as u64) {
        return Err(MultiPrecisionBaseExtensionError::SourceModulusTooLarge);
    }
    for i in 0..source.len() {
        for j in (i + 1)..source.len() {
            if gcd(source[i], source[j]) != 1 {
                return Err(MultiPrecisionBaseExtensionError::NonCoprimeSourceBasis);
            }
        }
    }
    Ok(())
}

fn inverse_mod(a: u64, modulus: u64) -> Result<u64, MultiPrecisionBaseExtensionError> {
    let (mut old_r, mut r) = (a as i128, modulus as i128);
    let (mut old_s, mut s) = (1i128, 0i128);

    while r != 0 {
        let quotient = old_r / r;
        (old_r, r) = (r, old_r - quotient * r);
        (old_s, s) = (s, old_s - quotient * s);
    }

    if old_r != 1 {
        return Err(MultiPrecisionBaseExtensionError::InverseDoesNotExist);
    }
    Ok(old_s.rem_euclid(modulus as i128) as u64)
}

fn mul_mod(a: u64, b: u64, modulus: u64) -> u64 {
    ((a as u128 * b as u128) % modulus as u128) as u64
}

fn sub_mod(a: u64, b: u64, modulus: u64) -> u64 {
    ((a as u128 + modulus as u128 - b as u128) % modulus as u128) as u64
}

/// Reconstruct the unique canonical source integer, center it in
/// [-floor(Q/2), ceil(Q/2)-1], then return its residues in each target modulus.
///
/// Source moduli must be pairwise coprime. Target moduli need only be >= 2;
/// they are not required to be coprime to source or to one another.
pub fn exact_centered_base_extend_multiprecision(
    residues: &[u64],
    source: &[u64],
    target: &[u64],
) -> Result<Vec<u64>, MultiPrecisionBaseExtensionError> {
    validate_source_basis(source)?;

    if residues.len() != source.len() {
        return Err(MultiPrecisionBaseExtensionError::WrongResidueCount);
    }
    if residues.iter().zip(source).any(|(&r, &q)| r >= q) {
        return Err(MultiPrecisionBaseExtensionError::NonCanonicalResidue);
    }
    if target.iter().any(|&p| p < 2) {
        return Err(MultiPrecisionBaseExtensionError::InvalidModulus);
    }

    // Incremental Garner reconstruction:
    // x is the exact partial reconstruction and prefix is q_0 ... q_(i-1).
    // At stage i, d_i = (r_i - x) * prefix^(-1) mod q_i.
    let mut x = BigUint32::zero();
    let mut prefix = BigUint32::from_u64(1);

    for (&residue, &qi) in residues.iter().zip(source) {
        let x_mod = x.rem_u64(qi).expect("validated nonzero source modulus");
        let prefix_mod = prefix.rem_u64(qi).expect("validated nonzero source modulus");
        let inverse = inverse_mod(prefix_mod, qi)?;
        let delta = sub_mod(residue, x_mod, qi);
        let digit = mul_mod(delta, inverse, qi);

        let mut term = prefix.clone();
        term.mul_u64_assign(digit);
        x.add_assign(&term);
        prefix.mul_u64_assign(qi);
    }

    // prefix is now Q. The centered representative is negative exactly
    // when canonical x > floor((Q - 1)/2); this maps even-Q midpoint to -Q/2.
    let mut threshold = prefix.clone();
    threshold
        .sub_assign(&BigUint32::from_u64(1))
        .expect("Q is positive");
    threshold.div2_assign();
    let is_negative = x.cmp_mag(&threshold) == core::cmp::Ordering::Greater;

    let mut output = Vec::with_capacity(target.len());
    for &p in target {
        let x_mod = x.rem_u64(p).expect("validated nonzero target modulus");
        if is_negative {
            let q_mod = prefix.rem_u64(p).expect("validated nonzero target modulus");
            output.push(sub_mod(x_mod, q_mod, p));
        } else {
            output.push(x_mod);
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::{
        exact_centered_base_extend_multiprecision, MultiPrecisionBaseExtensionError as Error,
    };
    use crate::big_uint32::BigUint32;

    fn encode_signed(x: i128, basis: &[u64]) -> Vec<u64> {
        basis.iter().map(|&q| x.rem_euclid(q as i128) as u64).collect()
    }

    #[test]
    fn exhaustive_small_centered_interval_matches_integer_oracle() {
        let source = [5, 7, 13];
        let target = [17, 19];
        let q = 5i128 * 7 * 13;
        for x in -(q / 2)..=(q / 2) {
            let got = exact_centered_base_extend_multiprecision(
                &encode_signed(x, &source), &source, &target
            ).unwrap();
            assert_eq!(got, encode_signed(x, &target), "x={x}");
        }
    }

    #[test]
    fn even_product_midpoint_maps_to_negative_half() {
        let source = [2, 3, 5];
        let target = [7, 11];
        let got = exact_centered_base_extend_multiprecision(&[1, 0, 0], &source, &target).unwrap();
        assert_eq!(got, encode_signed(-15, &target));
    }

    #[test]
    fn product_over_128_bits_and_negative_centered_value() {
        let source = [
            2, 3, 5, 7, 11, 13, 17, 19, 23, 29,
            31, 37, 41, 43, 47, 53, 59, 61, 67, 71,
            73, 79, 83, 89, 97, 101, 103, 107, 109, 113,
        ];
        let target = [101, 103, 107];
        let mut q = BigUint32::product_u64(&source).unwrap();
        assert!(q.limbs().len() > 4);

        q.sub_assign(&BigUint32::from_u64(123)).unwrap();
        let residues: Vec<u64> = source.iter()
            .map(|&m| q.rem_u64(m).unwrap())
            .collect();
        let got = exact_centered_base_extend_multiprecision(&residues, &source, &target)
            .unwrap();
        let expected: Vec<u64> = target.iter()
            .map(|&m| (-123i128).rem_euclid(m as i128) as u64)
            .collect();
        assert_eq!(got, expected);
    }

    #[test]
    fn large_basis_matches_independent_crt_golden_vectors() {
        // Golden vectors generated independently with the Python arbitrary-
        // precision CRT oracle (tools/reference/rns_crt_oracle.py).
        // The source product is 155 bits; targets are [127, 131, 137].
        let source = [
            2, 3, 5, 7, 11, 13, 17, 19, 23, 29,
            31, 37, 41, 43, 47, 53, 59, 61, 67, 71,
            73, 79, 83, 89, 97, 101, 103, 107, 109, 113,
        ];
        let target = [127, 131, 137];
        let cases: [([u64; 30], [u64; 3]); 4] = [
            (
                [1,2,4,6,10,12,16,18,22,28,30,36,40,42,46,52,58,60,66,70,72,78,82,88,96,100,102,106,108,112],
                [126,130,136],
            ),
            (
                [1,0,4,1,9,1,15,4,12,20,2,36,32,3,2,28,24,15,39,28,0,48,61,5,61,0,24,33,47,93],
                [64,73,0],
            ),
            (
                [1,0,4,4,2,9,0,17,5,3,6,36,36,5,29,39,57,3,46,21,0,75,12,12,65,0,67,86,94,11],
                [78,16,0],
            ),
            (
                [1,2,1,1,1,12,11,2,7,21,3,34,33,41,2,28,45,48,10,11,42,27,49,67,13,37,52,17,48,24],
                [102,112,129],
            ),
        ];

        for (residues, expected) in cases {
            let actual = exact_centered_base_extend_multiprecision(
                &residues, &source, &target
            ).unwrap();
            assert_eq!(actual.as_slice(), &expected);
        }
    }

    #[test]
    fn deterministic_boundary_and_random_vectors_match_integer_oracle() {
        // Fixed vectors generated from signed integers with an independent
        // arbitrary-precision integer oracle. Q is 155 bits and even.
        let source = [
            2, 3, 5, 7, 11, 13, 17, 19, 23, 29,
            31, 37, 41, 43, 47, 53, 59, 61, 67, 71,
            73, 79, 83, 89, 97, 101, 103, 107, 109, 113,
        ];
        let target = [127, 131, 137];
        let cases: [([u64; 30], [u64; 3]); 12] = [
            ([1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0], [59,72,71]),
            ([0,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1], [60,73,72]),
            ([0,0,3,4,2,6,4,9,8,7,30,12,0,37,29,17,5,1,56,52,50,44,40,34,26,22,20,16,14,10], [55,64,57]),
            ([1,0,2,3,9,7,13,10,15,22,1,25,0,6,18,36,54,60,11,19,23,35,43,55,71,79,83,91,95,103], [4,8,14]),
            ([1,2,4,6,10,12,16,18,22,28,30,36,40,42,46,52,58,60,66,70,72,78,82,88,96,100,102,106,108,112], [126,130,136]),
            ([1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1], [1,1,1]),
            ([1,0,3,4,2,6,4,9,8,7,30,12,0,37,29,17,5,1,56,52,50,44,40,34,26,22,20,16,14,10], [123,123,123]),
            ([0,0,2,3,9,7,13,10,15,22,1,25,0,6,18,36,54,60,11,19,23,35,43,55,71,79,83,91,95,103], [72,67,80]),
            ([1,1,3,5,9,11,15,17,21,27,29,35,39,41,45,51,57,59,65,69,71,77,81,87,95,99,101,105,107,111], [66,57,64]),
            ([0,0,3,4,5,9,4,4,11,24,25,16,8,37,4,19,13,4,22,4,4,50,44,23,96,86,88,28,10,77], [93,29,114]),
            ([1,1,0,5,10,12,12,10,2,2,17,0,31,13,45,31,3,13,13,1,59,57,21,17,71,71,89,48,103,79], [91,3,68]),
            ([0,1,4,5,1,10,8,4,13,26,19,23,38,20,46,38,6,13,6,45,26,34,45,12,7,49,17,18,24,70], [63,57,65]),
        ];

        for (residues, expected) in cases {
            let actual = exact_centered_base_extend_multiprecision(
                &residues, &source, &target
            ).unwrap();
            assert_eq!(actual.as_slice(), &expected);
        }
    }

    #[test]
    fn target_may_share_factor_with_source() {
        let source = [5, 7];
        let target = [5, 11];
        let got = exact_centered_base_extend_multiprecision(&[2, 5], &source, &target).unwrap();
        assert_eq!(got, vec![2, 1]); // x = 12
    }

    #[test]
    fn rejects_non_coprime_source_basis() {
        assert_eq!(
            exact_centered_base_extend_multiprecision(&[1, 2], &[6, 9], &[11]),
            Err(Error::NonCoprimeSourceBasis)
        );
    }

    #[test]
    fn rejects_noncanonical_residue() {
        assert_eq!(
            exact_centered_base_extend_multiprecision(&[5, 0], &[5, 7], &[11]),
            Err(Error::NonCanonicalResidue)
        );
    }

    #[test]
    fn rejects_wrong_residue_count() {
        assert_eq!(
            exact_centered_base_extend_multiprecision(&[1], &[5, 7], &[11]),
            Err(Error::WrongResidueCount)
        );
    }

    #[test]
    fn rejects_invalid_target_modulus() {
        assert_eq!(
            exact_centered_base_extend_multiprecision(&[1, 2], &[5, 7], &[1]),
            Err(Error::InvalidModulus)
        );
    }
}

}

mod rns_negacyclic_tensor {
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
}
