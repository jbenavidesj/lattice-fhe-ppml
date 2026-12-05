"""Exact-integer reference for the doctoral Paper 1 BFV tensor/scale step.

This is a mathematical test model, not production cryptography:
- Python integers provide arbitrary precision.
- Inputs are fixed centered integer representatives.
- Tensor components are NOT reduced modulo Q before scale-and-round.
- The file does not implement key generation, encryption, relinearization, RNS,
  parameter security, or a production sampling procedure.
"""
from fractions import Fraction
import unittest
import random


def fit(poly, n):
    return list(poly[:n]) + [0] * max(0, n - len(poly))


def add(a, b, n):
    aa, bb = fit(a, n), fit(b, n)
    return [aa[i] + bb[i] for i in range(n)]


def sub(a, b, n):
    aa, bb = fit(a, n), fit(b, n)
    return [aa[i] - bb[i] for i in range(n)]


def negacyclic_mul(a, b, n):
    aa, bb = fit(a, n), fit(b, n)
    out = [0] * n
    for i, x in enumerate(aa):
        for j, y in enumerate(bb):
            k = i + j
            if k < n:
                out[k] += x * y
            else:
                out[k - n] -= x * y
    return out


def mod_poly(a, q, n):
    return [x % q for x in fit(a, n)]


def centered_lift(a, q, n):
    out = []
    for x in fit(a, n):
        residue = x % q
        out.append(residue - q if residue > q // 2 else residue)
    return out


def round_nearest_away_from_zero(numerator, denominator):
    """Nearest integer; exact half ties are rounded away from zero."""
    if denominator <= 0:
        raise ValueError("denominator must be positive")
    sign = -1 if numerator < 0 else 1
    quotient, remainder = divmod(abs(numerator), denominator)
    if 2 * remainder >= denominator:
        quotient += 1
    return sign * quotient


def scale_round_poly(poly, t, q, n):
    return [
        round_nearest_away_from_zero(x * t, q)
        for x in fit(poly, n)
    ]


def phase(components, secret, n):
    total = [0] * n
    power = [1] + [0] * (n - 1)
    for component in components:
        total = add(total, negacyclic_mul(component, power, n), n)
        power = negacyclic_mul(power, secret, n)
    return total


def bfv_tensor_scale_reference(c0, c1, c0_prime, c1_prime,
                               secret, q, t, n):
    """Tensor over Z, scale/round, then reduce each output component mod q."""
    delta, remainder = divmod(q, t)
    tensor = [
        negacyclic_mul(c0, c0_prime, n),
        add(
            negacyclic_mul(c0, c1_prime, n),
            negacyclic_mul(c1, c0_prime, n), n
        ),
        negacyclic_mul(c1, c1_prime, n),
    ]
    scaled = [scale_round_poly(d, t, q, n) for d in tensor]
    output_mod_q = [mod_poly(d, q, n) for d in scaled]
    output_phase_centered = centered_lift(
        phase(output_mod_q, secret, n), q, n
    )
    return {
        "delta": delta,
        "remainder": remainder,
        "tensor": tensor,
        "scaled": scaled,
        "output_mod_q": output_mod_q,
        "output_phase_centered": output_phase_centered,
    }


def quotient_aware_noise_identity(m, e, m_prime, e_prime,
                                  c0, c1, c0_prime, c1_prime,
                                  secret, q, t, n):
    """Check the exact quotient-aware multiplication identity for test inputs."""
    delta, remainder = divmod(q, t)

    phase_1 = add(c0, negacyclic_mul(c1, secret, n), n)
    phase_2 = add(c0_prime, negacyclic_mul(c1_prime, secret, n), n)
    target_1 = add([delta * x for x in m], e, n)
    target_2 = add([delta * x for x in m_prime], e_prime, n)

    diff_1 = sub(phase_1, target_1, n)
    diff_2 = sub(phase_2, target_2, n)
    if any(x % q for x in diff_1 + diff_2):
        raise ValueError("input ciphertext does not satisfy BFV phase relation")

    quotient = [x // q for x in diff_1]
    quotient_prime = [x // q for x in diff_2]

    result = bfv_tensor_scale_reference(
        c0, c1, c0_prime, c1_prime, secret, q, t, n
    )
    m_product = negacyclic_mul(m, m_prime, n)
    cross = add(
        negacyclic_mul(m, e_prime, n),
        negacyclic_mul(m_prime, e, n), n
    )
    error_product = negacyclic_mul(e, e_prime, n)
    secret_squared = negacyclic_mul(secret, secret, n)

    rho = []
    for raw, rounded in zip(result["tensor"], result["scaled"]):
        rho.append([
            Fraction(rounded[i]) - Fraction(t * raw[i], q)
            for i in range(n)
        ])
    rho_phase = add(
        add(rho[0], negacyclic_mul(rho[1], secret, n), n),
        negacyclic_mul(rho[2], secret_squared, n), n
    )

    m_qprime = negacyclic_mul(m, quotient_prime, n)
    q_mprime = negacyclic_mul(quotient, m_prime, n)
    e_qprime = negacyclic_mul(e, quotient_prime, n)
    q_eprime = negacyclic_mul(quotient, e_prime, n)

    # No plaintext wrap is assumed in this reference test (h = 0).
    noise = [
        -Fraction(delta * remainder * m_product[i], q)
        + Fraction(t * delta * cross[i], q)
        + Fraction(t * error_product[i], q)
        - remainder * (m_qprime[i] + q_mprime[i])
        + t * (e_qprime[i] + q_eprime[i])
        + rho_phase[i]
        for i in range(n)
    ]

    quotient_after_scale = add(
        add(m_qprime, q_mprime, n),
        [t * x for x in negacyclic_mul(quotient, quotient_prime, n)], n
    )
    reconstructed = [
        Fraction(delta * m_product[i])
        + noise[i]
        + q * quotient_after_scale[i]
        for i in range(n)
    ]
    scaled_phase = phase(result["scaled"], secret, n)
    if reconstructed != [Fraction(x) for x in scaled_phase]:
        raise AssertionError("quotient-aware BFV noise identity failed")
    if any(x.denominator != 1 for x in noise):
        raise AssertionError("complete noise must be integral")

    result.update({
        "quotient": quotient,
        "quotient_prime": quotient_prime,
        "rounding_error": rho,
        "rounding_phase": rho_phase,
        "plaintext_product": m_product,
        "noise": [int(x) for x in noise],
        "quotient_after_scale": quotient_after_scale,
    })
    return result


class BFVReferenceTests(unittest.TestCase):
    def setUp(self):
        self.n = 4
        self.q = 1_000_000_007
        self.t = 17
        self.secret = [1, -1, 0, 1]
        self.m = [1, 0, -1, 0]
        self.e = [1, 0, 0, -1]
        self.m_prime = [0, 1, 0, 1]
        self.e_prime = [0, -1, 1, 0]

        # Large, centered component representatives deliberately produce
        # nonzero quotient polynomials in both input phase relations.
        self.c1 = [123456789, -234567890, 345678901, -456789012]
        self.c1_prime = [-111111111, 222222222, -333333333, 444444444]

        delta = self.q // self.t
        phase_1 = add([delta * x for x in self.m], self.e, self.n)
        phase_2 = add(
            [delta * x for x in self.m_prime], self.e_prime, self.n
        )
        self.c0 = centered_lift(
            sub(
                phase_1,
                negacyclic_mul(self.c1, self.secret, self.n), self.n
            ), self.q, self.n
        )
        self.c0_prime = centered_lift(
            sub(
                phase_2,
                negacyclic_mul(self.c1_prime, self.secret, self.n), self.n
            ), self.q, self.n
        )

    def test_negacyclic_product_reference_vector(self):
        self.assertEqual(
            negacyclic_mul([1, 2, 3, 4], [5, 6, 7, 8], 4),
            [-56, -36, 2, 60]
        )

    def test_rounding_error_bound_and_ties(self):
        for x in range(-100, 101):
            rounded = round_nearest_away_from_zero(x * self.t, self.q)
            error = abs(Fraction(rounded) - Fraction(x * self.t, self.q))
            self.assertLessEqual(error, Fraction(1, 2))
        self.assertEqual(round_nearest_away_from_zero(1, 2), 1)
        self.assertEqual(round_nearest_away_from_zero(-1, 2), -1)

    def test_quotient_aware_identity_and_plaintext_decode(self):
        result = quotient_aware_noise_identity(
            self.m, self.e, self.m_prime, self.e_prime,
            self.c0, self.c1, self.c0_prime, self.c1_prime,
            self.secret, self.q, self.t, self.n
        )
        expected = [x % self.t for x in result["plaintext_product"]]
        decoded = [
            round_nearest_away_from_zero(x * self.t, self.q) % self.t
            for x in result["output_phase_centered"]
        ]
        self.assertEqual(decoded, expected)
        self.assertEqual(result["quotient"], [0, -1, 1, -1])
        self.assertEqual(result["quotient_prime"], [0, 1, -1, 1])
        self.assertEqual(result["noise"], [-29, 3, 31, -27])

    def test_deterministic_randomized_quotient_aware_products(self):
        rng = random.Random(20261205)
        nonzero_quotient_pairs = 0

        for _ in range(200):
            secret = [rng.randint(-1, 1) for _ in range(self.n)]
            message = [0] * self.n
            message_prime = [0] * self.n
            message[rng.randrange(self.n)] = rng.choice([-1, 1])
            message_prime[rng.randrange(self.n)] = rng.choice([-1, 1])
            error = [rng.randint(-1, 1) for _ in range(self.n)]
            error_prime = [rng.randint(-1, 1) for _ in range(self.n)]
            c1 = [rng.randint(-self.q // 2, self.q // 2)
                  for _ in range(self.n)]
            c1_prime = [rng.randint(-self.q // 2, self.q // 2)
                        for _ in range(self.n)]

            delta = self.q // self.t
            phase_1 = add([delta * x for x in message], error, self.n)
            phase_2 = add(
                [delta * x for x in message_prime], error_prime, self.n
            )
            c0 = centered_lift(
                sub(phase_1, negacyclic_mul(c1, secret, self.n), self.n),
                self.q, self.n
            )
            c0_prime = centered_lift(
                sub(
                    phase_2,
                    negacyclic_mul(c1_prime, secret, self.n), self.n
                ), self.q, self.n
            )

            result = quotient_aware_noise_identity(
                message, error, message_prime, error_prime,
                c0, c1, c0_prime, c1_prime,
                secret, self.q, self.t, self.n
            )
            nonzero_quotient_pairs += int(
                any(result["quotient"]) and any(result["quotient_prime"])
            )

            decoded = [
                round_nearest_away_from_zero(x * self.t, self.q) % self.t
                for x in result["output_phase_centered"]
            ]
            expected = [
                x % self.t for x in result["plaintext_product"]
            ]
            self.assertEqual(decoded, expected)

        self.assertGreater(nonzero_quotient_pairs, 0)

    def test_reducing_tensor_before_scaling_is_not_equivalent(self):
        result = quotient_aware_noise_identity(
            self.m, self.e, self.m_prime, self.e_prime,
            self.c0, self.c1, self.c0_prime, self.c1_prime,
            self.secret, self.q, self.t, self.n
        )
        reduced_tensor = [
            centered_lift(mod_poly(d, self.q, self.n), self.q, self.n)
            for d in result["tensor"]
        ]
        wrong_scaled = [
            scale_round_poly(d, self.t, self.q, self.n)
            for d in reduced_tensor
        ]
        wrong_phase = centered_lift(
            phase(wrong_scaled, self.secret, self.n), self.q, self.n
        )
        wrong_decoded = [
            round_nearest_away_from_zero(x * self.t, self.q) % self.t
            for x in wrong_phase
        ]
        expected = [x % self.t for x in result["plaintext_product"]]
        self.assertNotEqual(wrong_decoded, expected)


if __name__ == "__main__":
    unittest.main(verbosity=2)
