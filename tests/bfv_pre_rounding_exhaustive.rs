use lattice_fhe_ppml::bfv_noise_bounds::bfv_multiplication_pre_rounding_error_bound;

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

#[derive(Clone, Copy)]
struct Fraction {
    num: u128,
    den: u128,
}

impl Fraction {
    fn new(num: u128, den: u128) -> Self {
        assert!(den > 0);
        let g = gcd(num, den);
        Self {
            num: num / g,
            den: den / g,
        }
    }

    fn add(self, rhs: Self) -> Self {
        let g = gcd(self.den, rhs.den);
        let left_factor = rhs.den / g;
        let right_factor = self.den / g;

        let num = self.num * left_factor + rhs.num * right_factor;
        let den = self.den * left_factor;

        Self::new(num, den)
    }

    fn ceil(self) -> u128 {
        self.num / self.den + u128::from(self.num % self.den != 0)
    }
}

fn exact_rational_oracle(
    n: u128,
    t: u128,
    q: u128,
    m1: u128,
    m2: u128,
    e1: u128,
    e2: u128,
    m12: u128,
) -> u128 {
    let delta = q / t;
    let r = q % t;

    let c = n * delta * (m1 * e2 + m2 * e1) + n * e1 * e2;

    let k_num = n * m1 * m2 + m12;

    // Independently add the three rational contributions:
    // t*C/Q + Delta*r*M12/Q
    // + (2*r*Q-r^2)*floor(K_num/t)/Q.
    let cross = Fraction::new(t * c, q);
    let floor = Fraction::new(delta * r * m12, q);
    let k_int = k_num / t;
    let quotient = Fraction::new((2 * r * q - r * r) * k_int, q);

    cross.add(floor).add(quotient).ceil()
}

#[test]
fn exhaustive_pre_rounding_bound_matches_independent_rational_oracle() {
    let mut checked = 0usize;

    for n in 1usize..=3 {
        for t in 2u128..=6 {
            for q in t..=(2 * t + 5) {
                for m1 in 0u128..=3 {
                    for m2 in 0u128..=3 {
                        for e1 in 0u128..=3 {
                            for e2 in 0u128..=3 {
                                for m12 in 0u128..=3 {
                                    let expected =
                                        exact_rational_oracle(n as u128, t, q, m1, m2, e1, e2, m12);

                                    let actual = bfv_multiplication_pre_rounding_error_bound(
                                        n, t, q, m1, m2, e1, e2, m12,
                                    )
                                    .expect("valid bounded test input");

                                    assert_eq!(
                                        actual, expected,
                                        "Mismatch: N={n}, t={t}, Q={q}, \
                                         M1={m1}, M2={m2}, E1={e1}, \
                                         E2={e2}, M12={m12}"
                                    );

                                    checked += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    assert_eq!(checked, 153_600);
    println!("Independent rational oracle: {checked} combinations passed.");
}
