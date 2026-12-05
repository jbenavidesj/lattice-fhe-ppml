"""Exact CRT model of the extended-basis BFV tensor scale step.

Exclusive to doctoral Paper 1:
An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for
Resource-Constrained Hardware Architectures.

This is a small-parameter mathematical reference, not production RNS code.
It uses exact Python integers, no floating point, no NTT, and no approximate
base extension. It demonstrates the range conditions for a QP lift, exact
scale-and-round in basis P, and exact centered reconstruction back to Q.
"""
from __future__ import annotations

from fractions import Fraction
from math import gcd
import random
import unittest


def validate_basis(basis):
    basis = tuple(basis)
    if not basis or any(not isinstance(x, int) or isinstance(x, bool) or x < 2
                        for x in basis):
        raise ValueError("basis must contain integers >= 2")
    for i, x in enumerate(basis):
        for y in basis[i + 1:]:
            if gcd(x, y) != 1:
                raise ValueError("basis moduli must be pairwise coprime")
    return basis


def product(basis):
    result = 1
    for q in validate_basis(basis):
        result *= q
    return result


def encode(value, basis):
    return tuple(value % q for q in validate_basis(basis))


def reconstruct(residues, basis):
    basis = validate_basis(basis)
    residues = tuple(residues)
    if len(residues) != len(basis):
        raise ValueError("residue count does not match basis")
    modulus = product(basis)
    total = 0
    for residue, q in zip(residues, basis):
        if not isinstance(residue, int) or not 0 <= residue < q:
            raise ValueError("noncanonical residue")
        partial = modulus // q
        total += residue * partial * pow(partial, -1, q)
    return total % modulus


def centered(value, modulus):
    if not 0 <= value < modulus:
        raise ValueError("value must be canonical")
    return value - modulus if value > (modulus - 1) // 2 else value


def round_nearest_away(numerator, denominator):
    if denominator <= 0:
        raise ValueError("denominator must be positive")
    sign = -1 if numerator < 0 else 1
    quotient, remainder = divmod(abs(numerator), denominator)
    if 2 * remainder >= denominator:
        quotient += 1
    return sign * quotient


def fit(poly, n):
    return list(poly[:n]) + [0] * max(0, n - len(poly))


def negacyclic_mul(a, b, n):
    a, b = fit(a, n), fit(b, n)
    out = [0] * n
    for i, x in enumerate(a):
        for j, y in enumerate(b):
            degree = i + j
            if degree < n:
                out[degree] += x * y
            else:
                out[degree - n] -= x * y
    return out


def tensor_components(c0, c1, c0p, c1p, n):
    return (
        negacyclic_mul(c0, c0p, n),
        [x + y for x, y in zip(
            negacyclic_mul(c0, c1p, n),
            negacyclic_mul(c1, c0p, n)
        )],
        negacyclic_mul(c1, c1p, n),
    )


def direct_scale_round(tensor, q, t, n):
    return [
        [round_nearest_away(x * t, q) for x in fit(component, n)]
        for component in tensor
    ]


def extended_basis_scale_round(tensor, q_basis, p_basis, t, n):
    """Lift tensor coefficients through QP, scale in P, return residues mod Q."""
    q_basis = validate_basis(q_basis)
    p_basis = validate_basis(p_basis)
    q_modulus = product(q_basis)
    p_modulus = product(p_basis)
    if any(gcd(qi, pj) != 1 for qi in q_basis for pj in p_basis):
        raise ValueError("Q and P bases must be mutually coprime")
    if p_modulus <= t * n * q_modulus + 1:
        raise ValueError("P does not satisfy the sufficient scale range bound")

    extended_basis = q_basis + p_basis
    extended_modulus = q_modulus * p_modulus
    output_q_residues = []
    diagnostics = []

    for component in tensor:
        scaled_component = []
        for coefficient in fit(component, n):
            # Exact encoding in QP, followed by centered reconstruction.
            lifted_residues = encode(coefficient, extended_basis)
            lifted_canonical = reconstruct(lifted_residues, extended_basis)
            lifted = centered(lifted_canonical, extended_modulus)
            if lifted != coefficient:
                raise AssertionError("QP lift wrapped: tensor range bound failed")

            # Scale/round only after exact tensor lift.
            scaled = round_nearest_away(lifted * t, q_modulus)

            # The P range condition makes the centered P representative exact.
            p_residues = encode(scaled, p_basis)
            p_canonical = reconstruct(p_residues, p_basis)
            p_centered = centered(p_canonical, p_modulus)
            if p_centered != scaled:
                raise AssertionError("P range bound failed after scale-and-round")

            # Switch the now-exact integer back to Q.
            scaled_component.append(scaled % q_modulus)
        output_q_residues.append([
            encode(x, q_basis) for x in scaled_component
        ])
        diagnostics.append(True)

    return output_q_residues, diagnostics


def direct_output_residues(tensor, q_basis, q, t, n):
    scaled = direct_scale_round(tensor, q, t, n)
    return [
        [encode(x, q_basis) for x in fit(component, n)]
        for component in scaled
    ]


class ExtendedBasisTests(unittest.TestCase):
    def setUp(self):
        self.q_basis = (5, 7)
        self.p_basis = (13, 17)
        self.q = product(self.q_basis)
        self.p = product(self.p_basis)
        self.t = 3
        self.n = 2

    def test_parameter_range_conditions(self):
        self.assertEqual(self.q, 35)
        self.assertEqual(self.p, 221)
        self.assertGreater(self.p, self.t * self.n * self.q + 1)
        self.assertGreater(self.q * self.p, self.n * self.q * self.q)

    def test_extended_basis_matches_direct_exact_scale_round(self):
        tensor = (
            [30, -31],
            [42, -43],
            [-44, 45],
        )
        got, diagnostics = extended_basis_scale_round(
            tensor, self.q_basis, self.p_basis, self.t, self.n
        )
        expected = direct_output_residues(
            tensor, self.q_basis, self.q, self.t, self.n
        )
        self.assertEqual(got, expected)
        self.assertTrue(all(diagnostics))

    def test_randomized_tensor_coefficients_match_direct_oracle(self):
        rng = random.Random(0xBF2026)
        for _ in range(1000):
            tensor = [
                [rng.randint(-self.n * self.q * self.q // 2,
                             self.n * self.q * self.q // 2)
                 for _ in range(self.n)]
                for _ in range(3)
            ]
            got, _ = extended_basis_scale_round(
                tensor, self.q_basis, self.p_basis, self.t, self.n
            )
            expected = direct_output_residues(
                tensor, self.q_basis, self.q, self.t, self.n
            )
            self.assertEqual(got, expected)

    def test_real_tensor_product_from_centered_ciphertext_components(self):
        rng = random.Random(0xC1F3)
        for _ in range(500):
            components = [
                [rng.randint(-(self.q // 2), self.q // 2)
                 for _ in range(self.n)]
                for _ in range(4)
            ]
            tensor = tensor_components(*components, self.n)
            got, _ = extended_basis_scale_round(
                tensor, self.q_basis, self.p_basis, self.t, self.n
            )
            expected = direct_output_residues(
                tensor, self.q_basis, self.q, self.t, self.n
            )
            self.assertEqual(got, expected)

    def test_rejects_insufficient_auxiliary_modulus(self):
        with self.assertRaises(ValueError):
            extended_basis_scale_round(
                ([1, 2], [3, 4], [5, 6]),
                self.q_basis, (11, 13), self.t, self.n
            )

    def test_rejects_non_coprime_extended_bases(self):
        with self.assertRaises(ValueError):
            extended_basis_scale_round(
                ([1, 2], [3, 4], [5, 6]),
                self.q_basis, (5, 13), self.t, self.n
            )

    def test_crt_roundtrip_on_signed_boundary_values(self):
        basis = self.q_basis + self.p_basis
        modulus = product(basis)
        for value in (-(modulus // 2), -1, 0, 1, modulus // 2):
            reconstructed = centered(reconstruct(encode(value, basis), basis),
                                      modulus)
            self.assertEqual(reconstructed, value)


if __name__ == "__main__":
    unittest.main(verbosity=2)
