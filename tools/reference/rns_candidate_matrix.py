"""Matrix evaluation of explicitly supplied RNS bases for doctoral Paper 1.

This module compares supplied bases; it does not generate or select cryptographic
parameters. Passing this checker is not a BFV security/correctness certification.
"""

from tools.reference.rns_candidate_checker import inspect_candidates
import unittest


def evaluate_basis_matrix(bases, N: int, callsite_z_max=None):
    """Return one report per supplied basis, preserving input order."""
    reports = []
    for index, basis in enumerate(bases):
        report = inspect_candidates(basis, N, callsite_z_max)
        limbs = report["limbs"]
        report["basis_index"] = index
        report["all_limbs_prime_u64"] = all(x["primality_u64"] is True for x in limbs)
        report["all_limbs_ntt_roots_verified"] = all(
            x["ntt_root_order_2N"] is not None for x in limbs
        )
        report["all_limbs_asymred_form_eligible"] = all(
            x["asymred_form"] is not None for x in limbs
        )
        report["all_limbs_asymred_domain_eligible"] = (
            None if callsite_z_max is None else all(
                x["asymred_callsite_domain"] is True for x in limbs
            )
        )
        # This is deliberately only an arithmetic/NTT screening flag.
        report["arithmetic_ntt_screen_pass"] = (
            report["pairwise_coprime"]
            and report["all_limbs_prime_u64"]
            and report["all_limbs_ntt_roots_verified"]
        )
        reports.append(report)
    return reports


class TestBasisMatrix(unittest.TestCase):
    def test_keeps_candidate_bases_separate(self):
        reports = evaluate_basis_matrix(((17, 41), (17, 17)), 4)
        self.assertEqual(len(reports), 2)
        self.assertTrue(reports[0]["arithmetic_ntt_screen_pass"])
        self.assertFalse(reports[1]["pairwise_coprime"])

    def test_asymred_is_reported_separately(self):
        reports = evaluate_basis_matrix(((17, 41),), 4, 100)
        report = reports[0]
        self.assertTrue(report["arithmetic_ntt_screen_pass"])
        self.assertFalse(report["all_limbs_asymred_form_eligible"])
        self.assertFalse(report["all_limbs_asymred_domain_eligible"])

    def test_empty_matrix_is_empty_and_does_not_select(self):
        self.assertEqual(evaluate_basis_matrix((), 4), [])

    def test_invalid_candidate_is_rejected(self):
        with self.assertRaises(ValueError):
            evaluate_basis_matrix(((17, 1),), 4)


if __name__ == "__main__":
    unittest.main(verbosity=2)
