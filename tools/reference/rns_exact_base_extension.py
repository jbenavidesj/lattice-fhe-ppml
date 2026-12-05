"""Exact limb-wise base extension for doctoral Paper 1.

Converts the centered representative of a residue vector in basis Q to
residues in a coprime target basis P using mixed-radix digits (Garner form).
It does not reconstruct the full integer with a CRT sum. Python integers are
still used for exact digit bookkeeping; this is a correctness reference, not
a constant-time or optimized production implementation.
"""
from __future__ import annotations

from math import gcd
import random
import unittest


def validate_basis(basis):
    basis = tuple(basis)
    if not basis or any(not isinstance(q, int) or isinstance(q, bool) or q < 2
                        for q in basis):
        raise ValueError("basis moduli must be integers >= 2")
    for i, q in enumerate(basis):
        if any(gcd(q, other) != 1 for other in basis[i + 1:]):
            raise ValueError("basis moduli must be pairwise coprime")
    return basis


def basis_product(basis):
    result = 1
    for q in validate_basis(basis):
        result *= q
    return result


def mixed_radix_digits(residues, basis):
    """Return unique digits a_i in [0,q_i) for x=sum_i a_i*prod_{j<i}q_j."""
    basis = validate_basis(basis)
    residues = tuple(residues)
    if len(residues) != len(basis):
        raise ValueError("residue count does not match basis")
    if any(not isinstance(a, int) or isinstance(a, bool) or not 0 <= a < q
           for a, q in zip(residues, basis)):
        raise ValueError("residues must be canonical integers")

    digits = []
    for i, qi in enumerate(basis):
        partial = 0
        prefix = 1
        for j in range(i):
            partial = (partial + digits[j] * prefix) % qi
            prefix = (prefix * basis[j]) % qi
        inverse = pow(prefix, -1, qi)
        digits.append(((residues[i] - partial) * inverse) % qi)
    return tuple(digits)


def evaluate_digits_mod(digits, source_basis, target_modulus):
    """Evaluate mixed-radix expansion modulo one target limb."""
    if target_modulus < 2:
        raise ValueError("target modulus must be >= 2")
    value = 0
    prefix = 1
    for digit, source_modulus in zip(digits, source_basis):
        value = (value + digit * prefix) % target_modulus
        prefix = (prefix * source_modulus) % target_modulus
    return value


def exact_centered_base_extend(residues, source_basis, target_basis):
    """Map centered CRT representative in source basis to target residues."""
    source_basis = validate_basis(source_basis)
    target_basis = validate_basis(target_basis)
    if any(gcd(q, p) != 1 for q in source_basis for p in target_basis):
        raise ValueError("source and target bases must be mutually coprime")

    digits = mixed_radix_digits(residues, source_basis)
    source_modulus = basis_product(source_basis)
    target_residues = []
    for p in target_basis:
        canonical = evaluate_digits_mod(digits, source_basis, p)
        # The mixed-radix value x is in [0,Q). Convert x to its centered lift.
        # If x > Q/2, the centered representative is x-Q.
        # Compare without reconstructing x: its mixed-radix digits are exact.
        x = 0
        prefix = 1
        for digit, q in zip(digits, source_basis):
            x += digit * prefix
            prefix *= q
        if x > source_modulus // 2:
            canonical = (canonical - source_modulus) % p
        target_residues.append(canonical)
    return tuple(target_residues)


def direct_centered_base_extend(residues, source_basis, target_basis):
    """Independent CRT oracle used only by tests."""
    source_basis = validate_basis(source_basis)
    target_basis = validate_basis(target_basis)
    q = basis_product(source_basis)
    x = 0
    for residue, qi in zip(residues, source_basis):
        partial = q // qi
        x += residue * partial * pow(partial, -1, qi)
    x %= q
    centered_x = x - q if x > q // 2 else x
    return tuple(centered_x % p for p in target_basis)


class ExactBaseExtensionTests(unittest.TestCase):
    def test_hand_computed_mixed_radix_digits(self):
        basis = (5, 7, 13)
        for x in range(5 * 7 * 13):
            residues = tuple(x % q for q in basis)
            digits = mixed_radix_digits(residues, basis)
            rebuilt = sum(
                digits[i] * __import__("math").prod(basis[:i])
                for i in range(len(basis))
            )
            self.assertEqual(rebuilt, x)

    def test_centered_extension_matches_independent_crt(self):
        source = (5, 7, 13)
        target = (17, 19)
        q = basis_product(source)
        for x in range(-q // 2, q // 2 + 1):
            residues = tuple(x % qi for qi in source)
            self.assertEqual(
                exact_centered_base_extend(residues, source, target),
                direct_centered_base_extend(residues, source, target)
            )

    def test_randomized_multi_limb_extension(self):
        rng = random.Random(0xB453E)
        source = (17, 19, 23, 29)
        target = (31, 37, 41)
        q = basis_product(source)
        for _ in range(5000):
            x = rng.randint(-(q // 2), q // 2)
            residues = tuple(x % qi for qi in source)
            self.assertEqual(
                exact_centered_base_extend(residues, source, target),
                direct_centered_base_extend(residues, source, target)
            )

    def test_negative_centered_values_and_midpoint(self):
        source = (5, 7)
        target = (11, 13)
        q = basis_product(source)
        values = (-q // 2, -1, 0, 1, q // 2)
        for x in values:
            residues = tuple(x % qi for qi in source)
            self.assertEqual(
                exact_centered_base_extend(residues, source, target),
                tuple(x % p for p in target)
            )

    def test_rejects_noncanonical_residues(self):
        with self.assertRaises(ValueError):
            exact_centered_base_extend((5, 0), (5, 7), (11, 13))

    def test_rejects_non_coprime_bases(self):
        with self.assertRaises(ValueError):
            exact_centered_base_extend((1, 2), (5, 7), (7, 11))

    def test_rejects_wrong_residue_count(self):
        with self.assertRaises(ValueError):
            exact_centered_base_extend((1,), (5, 7), (11, 13))


if __name__ == "__main__":
    unittest.main(verbosity=2)
