# Doctoral Paper 1 — Extended-Basis Reference Test Record

**Project:** Doctoral Paper 1  
**Title:** *An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures*  
**Repository:** `jbenavidesj/lattice-fhe-ppml`  
**Reference:** `tools/reference/bfv_rns_extended_scale_reference.py`  
**Validation date:** 2026-12-05  
**Environment:** Google Colab, as reported by the researcher

## Result

The researcher executed the reference test module in Google Colab after correcting two test-source defects. The reported result was:

```text
Ran 7 tests in 0.297s

OK
```

All seven tests passed:

1. `test_crt_roundtrip_on_signed_boundary_values`
2. `test_extended_basis_matches_direct_exact_scale_round`
3. `test_parameter_range_conditions`
4. `test_randomized_tensor_coefficients_match_direct_oracle`
5. `test_real_tensor_product_from_centered_ciphertext_components`
6. `test_rejects_insufficient_auxiliary_modulus`
7. `test_rejects_non_coprime_extended_bases`

## Corrections preserved

Two test-source corrections were incorporated:

- Replaced invalid hexadecimal seed `0xBFV2026` with valid deterministic seed `0xBF2026`.
- Replaced `-modulus // 2` with `-(modulus // 2)` in the signed-boundary test. For the odd combined modulus in this test, the former expression evaluates to a value outside the centered interval; the corrected expression tests the valid negative endpoint.

These changes correct the test source. They do not alter the mathematical routines under test.

## Scope and limitations

This result validates the small-parameter exact-integer reference model and the seven listed unit tests only. The reference uses Python arbitrary-precision integers and exact CRT reconstruction. It is not an efficient limb-wise RNS base-extension implementation, nor does it establish a complete BFV implementation, cryptographic security, constant-time behavior, NTT correctness, production readiness, or performance improvements.

The test output was supplied by the researcher from Google Colab. No GitHub Actions workflow was run for this validation.

## Source revision

The corrected reference was committed as:

- **Commit:** `c5c078c4d7e8d226d9d22f64a0c480774188a573`
- **Message:** `Fix deterministic test seed and centered CRT boundary`

