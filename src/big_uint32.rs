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
        assert!(product.limbs().len() > 8);
        assert_eq!(product.rem_u64(65537), Some(
            factors.iter().fold(1u128, |acc, x| (acc * (*x as u128)) % 65537) as u64
        ));
    }
}
