# Doctoral Paper 1 — Exact QP Tensor Integration Test Record

**Project:** Doctoral thesis Paper 1  
**Title:** *An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures*  
**Repository:** `jbenavidesj/lattice-fhe-ppml`  
**Tested revision:** `9cb47acfe20c0eb35e806e85e7be21d545e6ad10`  
**Execution environment:** Google Colab  
**Execution date:** 2026-12-05  
**Execution method:** Local Rust test suite; no GitHub Actions workflow was run.

## Purpose

Record the user's Colab execution of the exact QP extended-basis tensor reference added in `src/rns_extended_tensor.rs`, together with regression results for the complete Rust library test suite.

## Commands executed

Focused integration tests:

```bash
cargo test rns_extended_tensor -- --nocapture
```

Complete test suite:

```bash
cargo test -- --nocapture
```

## Results

### Focused QP integration tests

**Result: 5 passed, 0 failed, 0 ignored.**

The five passing tests were:

- `qp_tensor_matches_exact_integer_oracle_in_both_bases`
- `centered_boundary_coefficients_are_lifted_exactly`
- `rejects_inconsistent_polynomial_dimensions_across_limbs`
- `rejects_non_coprime_qp_union`
- `rejects_wrong_limb_count`

### Complete Rust test suite

**Result: 62 passed, 0 failed, 0 ignored.**

The suite included the arithmetic reference, AsymRed, multiprecision integer, modular polynomial, exact polynomial, RNS multiprecision base-extension, RNS negacyclic tensor, and QP extended-tensor modules.

Rust doc-tests: 0 tests; no failures.

## What this execution supports

The observed results establish that, at the tested repository revision:

1. The QP extended-tensor module is registered and compiled by the crate.
2. Its five unit tests pass, including comparison against an exact integer oracle in both bases.
3. The full 62-test Rust unit suite passes with the new module integrated.
4. The integration checks centered-boundary lifting and rejects the tested invalid basis, limb-count, and polynomial-dimension inputs.

The module computes the tensor components
\[
d_0=a_0b_0,\qquad d_1=a_0b_1+a_1b_0,\qquad d_2=a_1b_1
\]
in the Q and P residue bases after exact centered Q-to-P extension.

## Scope and limitations

This is a **reference-arithmetic integration test**, not evidence of a complete or production BFV implementation. In particular, this execution does not establish:

- the complete BFV multiplication pipeline or its final scale-and-round operation;
- an efficient production RNS base-extension algorithm;
- NTT integration, key generation, encryption, decryption, or relinearization;
- a cryptographic security proof, constant-time behavior, or side-channel resistance;
- performance, speedup, or resource-efficiency claims.

No cryptographic parameters are selected by this record. The results apply only to the tests and repository revision identified above.

## Provenance

The test counts and test names in this record were transcribed from the execution output supplied by the user from Google Colab on 2026-12-05. No GitHub Actions run was performed.
