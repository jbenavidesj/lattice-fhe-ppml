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
