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
    fn bit_len(&self) -> usize {
        match self.limbs.last() {
            None => 0,
            Some(&top) => (self.limbs.len() - 1) * 32 + (32 - top.leading_zeros() as usize),
        }
    }

    fn bit(&self, index: usize) -> bool {
        self.limbs
            .get(index / 32)
            .map(|limb| ((limb >> (index % 32)) & 1) != 0)
            .unwrap_or(false)
    }

    fn shl1_assign(&mut self) {
        let mut carry = 0u32;
        for limb in &mut self.limbs {
            let next = *limb >> 31;
            *limb = (*limb << 1) | carry;
            carry = next;
        }
        if carry != 0 {
            self.limbs.push(carry);
        }
    }

    fn set_bit(&mut self, index: usize) {
        let limb_index = index / 32;
        if self.limbs.len() <= limb_index {
            self.limbs.resize(limb_index + 1, 0);
        }
        self.limbs[limb_index] |= 1u32 << (index % 32);
    }

    /// Exact schoolbook multiplication of two arbitrary-width unsigned values.
    pub fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let mut out = vec![0u32; self.limbs.len() + other.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry = 0u128;
            for (j, &b) in other.limbs.iter().enumerate() {
                let index = i + j;
                let value = out[index] as u128 + (a as u128) * (b as u128) + carry;
                out[index] = value as u32;
                carry = value >> 32;
            }
            let mut index = i + other.limbs.len();
            while carry != 0 {
                if index == out.len() {
                    out.push(0);
                }
                let value = out[index] as u128 + carry;
                out[index] = value as u32;
                carry = value >> 32;
                index += 1;
            }
        }
        let mut result = Self { limbs: out };
        result.normalize();
        result
    }

    /// Exact unsigned division, returning (quotient, remainder).
    /// Returns None when the divisor is zero.
    pub fn div_rem(&self, divisor: &Self) -> Option<(Self, Self)> {
        if divisor.is_zero() {
            return None;
        }
        if self.cmp_mag(divisor) == Ordering::Less {
            return Some((Self::zero(), self.clone()));
        }
        let mut quotient = Self::zero();
        let mut remainder = Self::zero();
        for index in (0..self.bit_len()).rev() {
            remainder.shl1_assign();
            if self.bit(index) {
                remainder.add_assign(&Self::from_u64(1));
            }
            if remainder.cmp_mag(divisor) != Ordering::Less {
                remainder
                    .sub_assign(divisor)
                    .expect("comparison established ordering");
                quotient.set_bit(index);
            }
        }
        quotient.normalize();
        remainder.normalize();
        Some((quotient, remainder))
    }
}

#[cfg(test)]
mod tests {
    use super::{BigUint32, BigUint32Error};
    use core::cmp::Ordering;

    #[test]
    fn arbitrary_width_multiplication_matches_small_integer_oracle() {
        for a in 0u64..100 {
            for b in 0u64..100 {
                let product = BigUint32::from_u64(a).mul(&BigUint32::from_u64(b));
                assert_eq!(product, BigUint32::from_u64(a * b));
            }
        }
    }

    #[test]
    fn arbitrary_width_division_reconstructs_large_values() {
        let numerator = BigUint32::product_u64(&[u64::MAX, 97, 101, 103]).unwrap();
        let divisor = BigUint32::product_u64(&[97, 103]).unwrap();
        let (quotient, remainder) = numerator.div_rem(&divisor).unwrap();
        assert_eq!(quotient, BigUint32::product_u64(&[u64::MAX, 101]).unwrap());
        assert!(remainder.is_zero());
    }

    #[test]
    fn division_handles_remainder_and_zero_divisor() {
        let numerator = BigUint32::from_u64(1000);
        let divisor = BigUint32::from_u64(33);
        let (q, r) = numerator.div_rem(&divisor).unwrap();
        assert_eq!(q, BigUint32::from_u64(30));
        assert_eq!(r, BigUint32::from_u64(10));
        assert!(numerator.div_rem(&BigUint32::zero()).is_none());
    }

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
        let mut a = BigUint32 {
            limbs: vec![u32::MAX, u32::MAX],
        };
        a.add_assign(&BigUint32::from_u64(1));
        assert_eq!(a.limbs(), &[0, 0, 1]);
    }

    #[test]
    fn subtraction_propagates_borrow_across_limbs() {
        let mut a = BigUint32 {
            limbs: vec![0, 0, 1],
        };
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
        assert_eq!(
            product.rem_u64(65537),
            Some(
                factors
                    .iter()
                    .fold(1u128, |acc, x| (acc * (*x as u128)) % 65537) as u64
            )
        );
    }

    #[test]
    fn multi_limb_multiplication_and_division_preserve_full_width() {
        let a = BigUint32 {
            limbs: vec![u32::MAX; 12],
        };
        let b = BigUint32 {
            limbs: vec![u32::MAX; 9],
        };

        let product = a.mul(&b);
        let (quotient, remainder) = product.div_rem(&a).unwrap();

        assert_eq!(quotient, b);
        assert!(remainder.is_zero());
    }

    #[test]
    fn multi_limb_division_preserves_nonzero_remainder() {
        let a = BigUint32 {
            limbs: vec![u32::MAX; 10],
        };
        let b = BigUint32 {
            limbs: vec![u32::MAX; 7],
        };

        let mut numerator = a.mul(&b);
        let mut expected_remainder = a.clone();
        expected_remainder
            .sub_assign(&BigUint32::from_u64(1))
            .unwrap();
        numerator.add_assign(&expected_remainder);

        let (quotient, remainder) = numerator.div_rem(&a).unwrap();

        assert_eq!(quotient, b);
        assert_eq!(remainder, expected_remainder);
        assert!(remainder.cmp_mag(&a) == Ordering::Less);
    }
}
