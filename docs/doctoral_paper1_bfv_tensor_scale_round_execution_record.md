# Doctoral Paper 1 — Integrated BFV Tensor and Scale-and-Round Test Record

**Project:** An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures  
**Repository:** `jbenavidesj/lattice-fhe-ppml`  
**Date reported:** 2026-12-05  
**Validation environment:** Google Colab; Rust/Cargo installed in the temporary runtime  
**Execution source:** Full test output supplied by the researcher

## Scope

This record documents the integrated reference path in `src/bfv_tensor_scale_round.rs`. It composes:

1. Exact centered coefficient extension from the ciphertext modulus basis Q to auxiliary basis P.
2. The three-component BFV ciphertext tensor product in both Q and P.
3. Exact coefficientwise BFV scale-and-round for components d0, d1, and d2.

The module is an arbitrary-precision correctness/reference composition. It is not an optimized RNS implementation, a complete BFV encryption/decryption implementation, or a complete FHE scheme.

## Test execution

The researcher supplied the output of the full Rust test suite:

```text
running 74 tests
...
test bfv_tensor_scale_round::tests::complete_qp_tensor_scale_round_matches_direct_integer_oracle ... ok
test bfv_tensor_scale_round::tests::propagates_invalid_tensor_basis ... ok
test bfv_tensor_scale_round::tests::rejects_auxiliary_basis_that_is_too_small_for_scale_round ... ok
...
test result: ok. 74 passed; 0 failed; 0 ignored; 0 measured
...
Doc-tests lattice-fhe-ppml
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured
```

**Result:** 74 unit tests passed; 0 failed. The three tests for the integrated tensor/scale-round module passed as part of the full suite. The output also reports zero doc tests.

## What this validates

- The toy-parameter integrated QP tensor and scale-and-round path matches a direct signed-integer negacyclic tensor oracle for the tested fixture.
- The integration rejects an auxiliary basis that does not satisfy the scale-and-round range condition in the tested case.
- Invalid combined Q/P basis conditions are propagated as errors.
- The previously implemented arithmetic, multiprecision, RNS extension, tensor, and scale-round tests remained passing in the same full-suite run.

## Limitations

This test run does not establish production readiness, cryptographic security, constant-time behavior, side-channel resistance, optimized RNS base conversion, NTT integration, key generation, encryption/decryption, relinearization/key switching, bootstrapping, or performance gains. The toy fixture is a correctness test, not a selected cryptographic parameter set. No GitHub Actions run is claimed.

The test result is recorded as researcher-supplied execution evidence; it was not independently executed by this record-writing operation.
