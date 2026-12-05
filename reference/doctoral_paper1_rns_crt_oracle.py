"""Exact arbitrary-precision RNS/CRT reference oracle for doctoral Paper 1.

This is a research reference implementation, not a production cryptographic
implementation. Python integers provide exact arbitrary-precision arithmetic.
"""

from dataclasses import dataclass
from math import gcd
from typing import Iterable, Sequence


@dataclass(frozen=True)
class RNSBasis:
    moduli: tuple[int, ...]

    def __init__(self, moduli: Iterable[int]):
        values = tuple(int(q) for q in moduli)
        if not values:
            raise ValueError("RNS basis must contain at least one modulus")
        if any(q < 2 for q in values):
            raise ValueError("every RNS modulus must be at least 2")
        for i, qi in enumerate(values):
            for qj in values[i + 1:]:
                if gcd(qi, qj) != 1:
                    raise ValueError("RNS moduli must be pairwise coprime")
        object.__setattr__(self, "moduli", values)

    @property
    def Q(self) -> int:
        product = 1
        for q in self.moduli:
            product *= q
        return product

    def encode(self, value: int) -> tuple[int, ...]:
        return tuple(int(value) % q for q in self.moduli)

    def reconstruct(self, residues: Sequence[int]) -> int:
        if len(residues) != len(self.moduli):
            raise ValueError("residue count does not match basis")
        if any(not isinstance(r, int) for r in residues):
            raise ValueError("residues must be integers")
        if any(r < 0 or r >= q for r, q in zip(residues, self.moduli)):
            raise ValueError("residues must be canonical")
        Q = self.Q
        total = 0
        for residue, q in zip(residues, self.moduli):
            partial = Q // q
            inverse = pow(partial, -1, q)
            total += residue * partial * inverse
        return total % Q

    def center(self, canonical_value: int) -> int:
        if not isinstance(canonical_value, int):
            raise ValueError("value must be an integer")
        if canonical_value < 0 or canonical_value >= self.Q:
            raise ValueError("value must be canonical modulo Q")
        # For even Q this selects the interval [-Q/2, Q/2 - 1].
        if canonical_value > (self.Q - 1) // 2:
            return canonical_value - self.Q
        return canonical_value

    def decode_centered(self, residues: Sequence[int]) -> int:
        return self.center(self.reconstruct(residues))


def _self_test() -> None:
    # Pairwise-coprime basis; product exceeds 128 bits.
    basis = RNSBasis((65537, 65539, 65543, 65551, 65557, 65563))
    assert basis.Q.bit_length() > 96

    # Canonical and signed round trips.
    samples = (
        0, 1, -1, 2, -2,
        basis.Q // 2,
        -(basis.Q // 2),
        basis.Q - 1,
        (1 << 100) + 123456789,
        -((1 << 100) + 987654321),
    )
    for value in samples:
        residues = basis.encode(value)
        canonical = basis.reconstruct(residues)
        assert canonical == value % basis.Q
        assert basis.encode(canonical) == residues
        assert basis.decode_centered(residues) == basis.center(canonical)

    # Boundary behavior for odd Q: unique centered interval.
    odd = RNSBasis((3, 5, 7))
    assert odd.Q == 105
    assert odd.center(0) == 0
    assert odd.center(52) == 52
    assert odd.center(53) == -52
    assert odd.center(104) == -1

    # Even-Q tie convention.
    even = RNSBasis((2, 3, 5))
    assert even.Q == 30
    assert even.center(14) == 14
    assert even.center(15) == -15
    assert even.center(29) == -1

    # Deterministic randomized differential round trips.
    state = 0x5EED
    for _ in range(2000):
        state = (1103515245 * state + 12345) & ((1 << 64) - 1)
        value = (state << 80) - (state >> 1)
        if state & 1:
            value = -value
        assert basis.decode_centered(basis.encode(value)) == basis.center(value % basis.Q)

    # Invalid basis and malformed residue vectors must be rejected.
    for bad in ((), (1, 3), (6, 9), (5, 5)):
        try:
            RNSBasis(bad)
        except ValueError:
            pass
        else:
            raise AssertionError(f"invalid basis accepted: {bad}")

    for bad_residues in ((0,), (0, 0, 0, 0, 0, 0, 0),
                         (-1, 0, 0, 0, 0, 0),
                         (65537, 0, 0, 0, 0, 0)):
        try:
            basis.reconstruct(bad_residues)
        except ValueError:
            pass
        else:
            raise AssertionError(f"invalid residues accepted: {bad_residues}")

    print("RNS/CRT exact reference: PASS")
    print(f"limbs={len(basis.moduli)} Q_bits={basis.Q.bit_length()}")
    print("canonical/signed round trips: PASS")
    print("odd/even centered-boundary conventions: PASS")
    print("randomized differential cases: 2000 PASS")
    print("invalid basis/residue rejection: PASS")


if __name__ == "__main__":
    _self_test()
