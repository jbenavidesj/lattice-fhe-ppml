# Doctoral Paper 1 — BFV Noise-Bound Reference Execution Record

## Scope

This record documents the user-reported Rust test execution for the arithmetic coefficient-magnitude bound module `src/bfv_noise_bounds.rs` in the doctoral Paper 1 repository.

The module provides conservative absolute coefficient bounds for:
- addition and subtraction using the triangle inequality;
- negacyclic polynomial products using the ring-dimension factor;
- the three tensor components, with separate bounds for the cross terms.

These are arithmetic magnitude bounds. They are **not**, by themselves, a complete BFV decryption-noise recurrence, a correctness proof for a complete encryption/evaluation/decryption pipeline, or a security analysis.

## Validation environment and result

On 2026-12-05, the user supplied the output of:

```bash
cargo test -- --nocapture
```

Reported result:

```text
running 80 tests
...
test result: ok. 80 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
...
Doc-tests lattice_fhe_ppml
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

All six tests in `bfv_noise_bounds` passed, including:
- `addition_uses_triangle_inequality`
- `negacyclic_product_includes_ring_dimension_factor`
- `rejects_arithmetic_overflow`
- `subtraction_uses_same_absolute_bound_as_addition`
- `rejects_zero_ring_dimension`
- `tensor_components_have_separate_cross_term_bounds`

The final test expectation had previously been corrected: for the supplied fixture, the cross-term bound is
\[
N(A_0B_1+A_1B_0)=4(2\cdot7+3\cdot5)=116.
\]
The passing full-suite output includes this corrected test.

## Evidence limitations

- The execution result is user-supplied terminal output; no GitHub Actions run is claimed.
- This record documents tests of the reference arithmetic-bound module, not a production BFV implementation.
- No performance, constant-time, side-channel, cryptographic-security, or complete BFV correctness claim is made.
- A full BFV noise recurrence must separately model encryption error, message embedding, evaluation operations, key switching/relinearization, modulus and scale transitions, and the exact decryption convention before it can support a correctness margin.

## Project identity

This work belongs exclusively to thesis Paper 1:

**An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures.**
