//! Exact-integer reference arithmetic for the doctoral BFV groundwork.
//!
//! This module is NOT a BFV implementation. It provides scalar polynomial
//! evaluation and negacyclic polynomial multiplication over signed integers,
//! for deterministic reference testing before modular encryption is added.

/// Evaluate a univariate integer polynomial with Horner's rule.
/// Coefficients are supplied in ascending degree order.
/// Returns None if the exact result overflows i128.
pub fn evaluate_integer_polynomial(coefficients: &[i128], x: i128) -> Option<i128> {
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
pub fn negacyclic_multiply(lhs: &[i128], rhs: &[i128]) -> Option<Vec<i128>> {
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
                let horner = evaluate_integer_polynomial(&coefficients, x).unwrap();
                let mut direct = 0i128;
                let mut power = 1i128;
                for &coefficient in &coefficients {
                    direct = direct
                        .checked_add(coefficient.checked_mul(power).unwrap())
                        .unwrap();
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

        for (x, expected) in [(-10, -9090), (-1, 0), (0, 10), (1, 40), (10, 11110)] {
            assert_eq!(evaluate_integer_polynomial(&positive, x), Some(expected));
        }

        assert_eq!(evaluate_integer_polynomial(&alternating, 10), Some(-9090));
        assert_eq!(evaluate_integer_polynomial(&alternating, -10), Some(11110));
    }

    #[test]
    fn exhaustive_scalar_profile_proves_plaintext_no_wrap_bound() {
        const MAX_ABS_RESULT: i128 = 11_110;
        const PLAINTEXT_MODULUS: i128 = 22_221;

        assert!(PLAINTEXT_MODULUS > 2 * MAX_ABS_RESULT);

        for a0 in -10i128..=10 {
            for a1 in -10i128..=10 {
                for a2 in -10i128..=10 {
                    for a3 in -10i128..=10 {
                        let coefficients = [a0, a1, a2, a3];

                        for x in -10i128..=10 {
                            let horner = evaluate_integer_polynomial(&coefficients, x).unwrap();

                            let mut direct = 0i128;
                            let mut power = 1i128;

                            for &coefficient in &coefficients {
                                direct = direct
                                    .checked_add(coefficient.checked_mul(power).unwrap())
                                    .unwrap();
                                power = power.checked_mul(x).unwrap();
                            }

                            assert_eq!(horner, direct);
                            assert!(
                                horner.abs() <= MAX_ABS_RESULT,
                                "bound exceeded: x={x}, coefficients={coefficients:?}"
                            );
                            assert!(
                                (-PLAINTEXT_MODULUS / 2..=PLAINTEXT_MODULUS / 2).contains(&horner),
                                "plaintext wrap: result={horner}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn negacyclic_reference_product_n4() {
        let a = [1, 2, 3, 4];
        let b = [5, 6, 7, 8];
        assert_eq!(negacyclic_multiply(&a, &b), Some(vec![-56, -36, 2, 60]));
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
        assert_eq!(negacyclic_multiply(&a, &b), negacyclic_multiply(&b, &a));
    }

    #[test]
    fn rejects_invalid_shapes_and_checked_overflow() {
        assert_eq!(negacyclic_multiply(&[], &[]), None);
        assert_eq!(negacyclic_multiply(&[1, 2], &[1]), None);
        assert_eq!(evaluate_integer_polynomial(&[i128::MAX, 1], 2), None);
        assert_eq!(negacyclic_multiply(&[i128::MAX, 0], &[2, 0]), None);
    }
}
