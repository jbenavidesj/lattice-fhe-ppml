"""Candidate-limb constraint checker for doctoral Paper 1.

Reports arithmetic eligibility only. It does not select parameters, find NTT roots,
prove BFV correctness/security, or establish AsymRed performance.
"""

from math import gcd, prod
import unittest


def is_prime_u64(n: int) -> bool:
    """Deterministic Miller-Rabin for integers in [0, 2**64)."""
    if not isinstance(n, int) or isinstance(n, bool) or not 0 <= n < 2**64:
        raise ValueError("Miller-Rabin input must be an integer in [0, 2**64)")
    if n < 2:
        return False
    small_primes = (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37)
    for p in small_primes:
        if n % p == 0:
            return n == p
    d, s = n - 1, 0
    while d % 2 == 0:
        s += 1
        d //= 2
    for a in (2, 325, 9375, 28178, 450775, 9780504, 1795265022):
        if a % n == 0:
            continue
        x = pow(a, d, n)
        if x in (1, n - 1):
            continue
        for _ in range(s - 1):
            x = pow(x, 2, n)
            if x == n - 1:
                break
        else:
            return False
    return True


def asymred_form(q: int):
    """Return (w, delta) for supported q=2**w-delta, else None."""
    for w in (54, 55):
        delta = (1 << w) - q
        if 1 <= delta <= (1 << (w // 2)) - 1:
            return {"w": w, "delta": delta}
    return None


def inspect_candidates(moduli, N: int, callsite_z_max=None):
    """Inspect supplied candidates without choosing or freezing any parameters."""
    qs = tuple(moduli)
    if not qs or any(not isinstance(q, int) or isinstance(q, bool) or q < 2 for q in qs):
        raise ValueError("moduli must be a nonempty sequence of integers >= 2")
    if not isinstance(N, int) or isinstance(N, bool) or N < 2:
        raise ValueError("N must be an integer >= 2")
    if callsite_z_max is not None and (
        not isinstance(callsite_z_max, int) or isinstance(callsite_z_max, bool)
        or callsite_z_max < 0
    ):
        raise ValueError("callsite_z_max must be a nonnegative integer")

    pairwise = all(gcd(qs[i], qs[j]) == 1
                   for i in range(len(qs)) for j in range(i + 1, len(qs)))
    limbs = []
    for q in qs:
        prime = is_prime_u64(q) if q < 2**64 else None
        divides = (q - 1) % (2 * N) == 0
        form = asymred_form(q)
        domain_ok = None if callsite_z_max is None else callsite_z_max <= (q - 1) ** 2
        limbs.append({
            "q": q,
            "primality_u64": prime,
            "ntt_divisibility": divides,
            "prime_field_ntt_candidate": prime is True and divides,
            "asymred_form": form,
            "asymred_callsite_domain": domain_ok,
        })
    return {
        "N": N,
        "Q": prod(qs),
        "Q_bit_length": prod(qs).bit_length(),
        "pairwise_coprime": pairwise,
        "limbs": limbs,
    }


class TestCandidateChecker(unittest.TestCase):
    def test_deterministic_primality(self):
        self.assertTrue(is_prime_u64(2))
        self.assertTrue(is_prime_u64(18446744073709551557))
        self.assertFalse(is_prime_u64(21))
        self.assertFalse(is_prime_u64(1))

    def test_rejects_primality_input_outside_u64(self):
        with self.assertRaises(ValueError):
            is_prime_u64(2**64)

    def test_ntt_divisibility_and_prime_candidate(self):
        report = inspect_candidates((17, 41), 4)
        self.assertTrue(report["limbs"][0]["ntt_divisibility"])
        self.assertTrue(report["limbs"][0]["prime_field_ntt_candidate"])
        self.assertTrue(report["limbs"][1]["prime_field_ntt_candidate"])

    def test_pairwise_coprimality(self):
        self.assertTrue(inspect_candidates((17, 41), 4)["pairwise_coprime"])
        self.assertFalse(inspect_candidates((15, 25), 2)["pairwise_coprime"])

    def test_asymred_special_form(self):
        q = 2**54 - 1
        self.assertEqual(asymred_form(q), {"w": 54, "delta": 1})
        self.assertIsNone(asymred_form(17))

    def test_asymred_callsite_bound(self):
        q = 2**54 - 1
        report = inspect_candidates((q,), 4, (q - 1) ** 2)
        self.assertTrue(report["limbs"][0]["asymred_callsite_domain"])
        report = inspect_candidates((q,), 4, (q - 1) ** 2 + 1)
        self.assertFalse(report["limbs"][0]["asymred_callsite_domain"])

    def test_rejects_bad_parameters(self):
        for basis, degree in (((), 4), ((3, 5), 1), ((3, True), 4), ((3, 5), True)):
            with self.assertRaises(ValueError):
                inspect_candidates(basis, degree)

    def test_reports_without_selecting_parameters(self):
        report = inspect_candidates((17, 41), 4)
        self.assertEqual(report["Q"], 697)
        self.assertEqual(report["Q_bit_length"], 10)
        self.assertIsNone(report["limbs"][0]["asymred_callsite_domain"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
