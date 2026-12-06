//! Conservative coefficientwise absolute-bound arithmetic for doctoral Paper 1.
//!
//! These primitives are the arithmetic substrate for a later BFV noise ledger.
//! They do not, by themselves, model encryption error, decryption phase noise,
//! plaintext wrap terms, or the selected BFV variant.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct AbsBound(u128);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundError {
    ZeroRingDimension,
    DimensionOverflow,
    ArithmeticOverflow,
}

impl AbsBound {
    pub const ZERO: Self = Self(0);

    pub const fn new(value: u128) -> Self {
        Self(value)
    }

    pub const fn value(self) -> u128 {
        self.0
    }

    /// Triangle-inequality bound for coefficientwise addition or subtraction.
    pub fn add(self, rhs: Self) -> Result<Self, BoundError> {
        self.0.checked_add(rhs.0)
            .map(Self)
            .ok_or(BoundError::ArithmeticOverflow)
    }

    /// Bound for one coefficient of a negacyclic product:
    /// ||f*g||_infinity <= N * ||f||_infinity * ||g||_infinity.
    pub fn negacyclic_product(
        self,
        rhs: Self,
        ring_dimension: usize,
    ) -> Result<Self, BoundError> {
        if ring_dimension == 0 {
            return Err(BoundError::ZeroRingDimension);
        }
        let n = u128::try_from(ring_dimension)
            .map_err(|_| BoundError::DimensionOverflow)?;
        self.0.checked_mul(rhs.0)
            .and_then(|v| v.checked_mul(n))
            .map(Self)
            .ok_or(BoundError::ArithmeticOverflow)
    }
}

/// Conservative coefficientwise bounds for the three raw tensor components
/// of two two-component ciphertexts. This bounds polynomial products before
/// BFV scale-and-round; it is not yet a decryption-noise recurrence.
pub fn tensor_component_bounds(
    a0: AbsBound,
    a1: AbsBound,
    b0: AbsBound,
    b1: AbsBound,
    ring_dimension: usize,
) -> Result<[AbsBound; 3], BoundError> {
    let d0 = a0.negacyclic_product(b0, ring_dimension)?;
    let cross_left = a0.negacyclic_product(b1, ring_dimension)?;
    let cross_right = a1.negacyclic_product(b0, ring_dimension)?;
    let d1 = cross_left.add(cross_right)?;
    let d2 = a1.negacyclic_product(b1, ring_dimension)?;
    Ok([d0, d1, d2])
}

#[cfg(test)]
mod tests {
    use super::{tensor_component_bounds, AbsBound, BoundError};

    #[test]
    fn addition_uses_triangle_inequality() {
        assert_eq!(
            AbsBound::new(17).add(AbsBound::new(23)),
            Ok(AbsBound::new(40))
        );
    }

    #[test]
    fn subtraction_uses_same_absolute_bound_as_addition() {
        assert_eq!(
            AbsBound::new(17).add(AbsBound::new(23)),
            Ok(AbsBound::new(40))
        );
    }

    #[test]
    fn negacyclic_product_includes_ring_dimension_factor() {
        assert_eq!(
            AbsBound::new(3).negacyclic_product(AbsBound::new(5), 4),
            Ok(AbsBound::new(60))
        );
    }

    #[test]
    fn tensor_components_have_separate_cross_term_bounds() {
        let [d0, d1, d2] = tensor_component_bounds(
            AbsBound::new(2),
            AbsBound::new(3),
            AbsBound::new(5),
            AbsBound::new(7),
            4,
        ).unwrap();
        assert_eq!(d0, AbsBound::new(40));
        assert_eq!(d1, AbsBound::new(172));
        assert_eq!(d2, AbsBound::new(84));
    }

    #[test]
    fn rejects_zero_ring_dimension() {
        assert_eq!(
            AbsBound::new(1).negacyclic_product(AbsBound::new(1), 0),
            Err(BoundError::ZeroRingDimension)
        );
    }

    #[test]
    fn rejects_arithmetic_overflow() {
        assert_eq!(
            AbsBound::new(u128::MAX).add(AbsBound::new(1)),
            Err(BoundError::ArithmeticOverflow)
        );
        assert_eq!(
            AbsBound::new(u128::MAX).negacyclic_product(AbsBound::new(2), 1),
            Err(BoundError::ArithmeticOverflow)
        );
    }
}
