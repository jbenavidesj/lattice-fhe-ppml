# Arithmetic reference Rust test record

## Scope

This record documents the user-reported execution of `arithmetic_reference.rs` in Rust Playground. It covers exact-integer scalar polynomial evaluation and signed negacyclic polynomial multiplication. It is not a BFV encryption test, a ciphertext-noise analysis, a security evaluation, or a performance benchmark.

## Execution environment

- Environment: Rust Playground
- Mode selected: Test
- Build profile selected: Release
- Rust compiler version: not recorded
- Execution date: 2026-12-04
- Execution performed by the user; output transcribed as reported.

## Test output

```text
running 6 tests
test tests::cubic_horner_matches_direct_integer_evaluation_on_domain ... ok
test tests::negacyclic_multiplication_is_commutative ... ok
test tests::negacyclic_reference_product_n4 ... ok
test tests::cubic_reference_values_and_sign_boundaries ... ok
test tests::negacyclic_structural_identities ... ok
test tests::rejects_invalid_shapes_and_checked_overflow ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## What this execution supports

The reported Rust test run supports the following limited conclusions for the tested implementation and cases:

1. Horner evaluation agrees with direct exact-integer evaluation over the tested coefficient patterns and every integer input from -10 through 10.
2. The specified cubic reference values and sign-boundary cases pass.
3. The (N=4) negacyclic reference product returns the expected coefficient vector ([-56,-36,2,60]).
4. The tested structural identities hold, including (X^3X=-1) modulo (X^4+1), multiplication by one and zero, and commutativity for the test vectors.
5. Invalid polynomial shapes and the tested checked-overflow cases are rejected.

## Limitations

- The compiler version and a permanent Playground permalink were not recorded.
- This is a Rust Playground execution, not a local build or GitHub Actions run.
- The tests cover reference arithmetic only; they do not implement BFV encryption, decryption, key generation, ciphertext multiplication, relinearization, or evaluation keys.
- The tests do not establish a general formal proof, cryptographic security, ciphertext-noise correctness, constant-time behavior, side-channel resistance, NTT compatibility, or performance.
- The (N=4) ring is a hand-checkable test dimension, not a cryptographic parameter choice.

The repository should continue to describe these routines as pre-BFV exact-integer reference arithmetic until a complete BFV construction is implemented and independently validated.
