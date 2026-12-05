"""Exact arbitrary-precision RNS/CRT reference oracle for doctoral Paper 1.

This is a research reference implementation, not production cryptographic code.
It uses Python integers for exact arithmetic and deliberately avoids floating point.
"""

from __future__ import annotations

from math import gcd
from random import Random
import unittest


def validate_basis(moduli: tuple[int, ...] | list[int]) -> tuple[int, ...]:
    """Return a validated immutable basis of pairwise-coprime moduli."""
    qs = tuple(moduli)
    if not qs:
        raise ValueError("RNS basis must contain at least one modulus")
    if any(not isinstance(q, int) or isinstance(q, bool) or q < 2 for q in qs):
        raise ValueError("every limb modulus must be an integer >= 2")
    for i, qi in enumerate(qs):
        for qj in qs[i + 1:]:
            if gcd(qi, qj) != 1:
                raise ValueError("RNS limb moduli must be pairwise coprime")
    return qs


def basis_product(moduli: tuple[int, ...] | list[int]) -> int:
    """Compute Q exactly; Python integers do not overflow."""
    qs = validate_basis(moduli)
    product = 1
    for q in qs:
        product *= q
    return product


def encode_residue(value: int, moduli: tuple[int, ...] | list[int]) -> tuple[int, ...]:
    """Encode an integer as canonical residues in the supplied RNS basis."""
    if not isinstance(value, int) or isinstance(value, bool):
        raise TypeError("value must be an integer")
    qs = validate_basis(moduli)
    return tuple(value % q for q in qs)


def reconstruct_canonical(
    residues: tuple[int, ...] | list[int],
    moduli: tuple[int, ...] | list[int],
) -> int:
    """Reconstruct the unique canonical CRT representative in [0, Q-1]."""
    qs = validate_basis(moduli)
    rs = tuple(residues)
    if len(rs) != len(qs):
        raise ValueError("residue count must equal basis size")
    for r, q in zip(rs, qs):
        if not isinstance(r, int) or isinstance(r, bool) or not 0 <= r < q:
            raise ValueError("each residue must be a canonical integer for its limb")

    Q = basis_product(qs)
    total = 0
    for r, q in zip(rs, qs):
        partial = Q // q
        inverse = pow(partial, -1, q)
        total += r * partial * inverse
    return total % Q


def centered_lift(canonical: int, modulus: int) -> int:
    """Use the deterministic interval [-floor(Q/2), ceil(Q/2)-1].

    For even Q, the tie Q/2 is represented as -Q/2.
    For odd Q, this is the symmetric interval [-(Q-1)/2, (Q-1)/2].
    """
    if not isinstance(modulus, int) or isinstance(modulus, bool) or modulus < 2:
        raise ValueError("modulus must be an integer >= 2")
    if not isinstance(canonical, int) or isinstance(canonical, bool):
        raise TypeError("canonical representative must be an integer")
    if not 0 <= canonical < modulus:
        raise ValueError("canonical representative must lie in [0, Q-1]")
    if canonical > (modulus - 1) // 2:
        return canonical - modulus
    return canonical


def reconstruct_centered(
    residues: tuple[int, ...] | list[int],
    moduli: tuple[int, ...] | list[int],
) -> int:
    """Reconstruct residues and return their centered integer lift."""
    Q = basis_product(moduli)
    return centered_lift(reconstruct_canonical(residues, moduli), Q)


class TestExactRNSCRTOracle(unittest.TestCase):
    def test_basis_validation_and_product(self):
        self.assertEqual(basis_product((3, 5, 7)), 105)
        with self.assertRaises(ValueError):
            validate_basis(())
        with self.assertRaises(ValueError):
            validate_basis((3, 9))
        with self.assertRaises(ValueError):
            validate_basis((1, 5))

    def test_round_trip_canonical_and_centered_boundaries(self):
        basis = (5, 7, 11)
        Q = basis_product(basis)
        values = (0, 1, 2, Q // 2, Q - 2, Q - 1, -1, -2, -Q // 2)
        for value in values:
            residues = encode_residue(value, basis)
            canonical = reconstruct_canonical(residues, basis)
            self.assertEqual(canonical, value % Q)
            centered = centered_lift(canonical, Q)
            self.assertEqual(encode_residue(centered, basis), residues)

    def test_even_modulus_midpoint_tie(self):
        # The chosen even-Q convention maps Q/2 to -Q/2.
        self.assertEqual(centered_lift(12, 24), -12)
        self.assertEqual(centered_lift(11, 24), 11)
        self.assertEqual(centered_lift(13, 24), -11)

    def test_odd_modulus_centered_interval(self):
        self.assertEqual(centered_lift(5, 11), 5)
        self.assertEqual(centered_lift(6, 11), -5)

    def test_rejects_bad_residue_vectors(self):
        basis = (5, 7, 11)
        with self.assertRaises(ValueError):
            reconstruct_canonical((1, 2), basis)
        with self.assertRaises(ValueError):
            reconstruct_canonical((5, 2, 3), basis)
        with self.assertRaises(ValueError):
            reconstruct_canonical((-1, 2, 3), basis)

    def test_large_product_beyond_u128(self):
        basis = (2**61 - 1, 2**59 - 1, 2**53 - 1)
        Q = basis_product(basis)
        self.assertGreater(Q.bit_length(), 128)
        values = (0, 1, -1, Q // 2, -(Q // 2), Q - 1)
        for value in values:
            residues = encode_residue(value, basis)
            self.assertEqual(reconstruct_canonical(residues, basis), value % Q)

    def test_deterministic_randomized_differential_round_trips(self):
        rng = Random(0xC47)
        bases = ((3, 5, 7), (5, 11, 13), (17, 19, 23, 29))
        for basis in bases:
            Q = basis_product(basis)
            for _ in range(500):
                value = rng.randrange(-2 * Q, 2 * Q + 1)
                residues = encode_residue(value, basis)
                self.assertEqual(reconstruct_canonical(residues, basis), value % Q)
                centered = reconstruct_centered(residues, basis)
                self.assertEqual(encode_residue(centered, basis), residues)


if __name__ == "__main__":
    unittest.main(verbosity=2)
