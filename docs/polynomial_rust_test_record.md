# Polynomial module Rust test record

## Scope

This record documents the user-reported Rust Playground test execution of `polynomial.rs`. The module provides exact-integer addition, subtraction, and negacyclic multiplication in \(\mathbb Z[X]/(X^N+1)\), with checked i128 arithmetic. It is not a BFV implementation.

## Execution environment

- Environment: Rust Playground
- Mode selected: Test
- Build profile selected: Release
- Rust compiler version: not recorded
- Execution date: 2026-12-04
- Execution performed by the user; output transcribed as reported.

## Test output

```text
running 7 tests
test tests::addition_and_subtraction_are_exact ... ok
test tests::constructs_and_preserves_fixed_dimension ... ok
test tests::multiplication_is_commutative_for_test_vectors ... ok
test tests::negacyclic_product_matches_reference_vector ... ok
test tests::negacyclic_wrap_uses_negative_sign ... ok
test tests::rejects_dimension_mismatch ... ok
test tests::reports_checked_arithmetic_overflow ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The user also reported the beginning of the subsequent zero-test harness output, but did not provide its complete final line. The seven unit tests above are fully reported as passing.

## What this execution supports

For the tested implementation and cases, the output supports that:

1. Polynomial construction rejects an empty coefficient vector and preserves the fixed dimension.
2. Addition and subtraction return the expected exact integer coefficient vectors.
3. The reference \(N=4\) negacyclic product returns \([-56,-36,2,60]\).
4. The wrap rule \(X^N=-1\) is applied with the negative sign in the tested case.
5. Operations reject operands with mismatched dimensions.
6. Checked arithmetic reports the tested i128 overflow.
7. Multiplication is commutative for the tested vectors.

## Limitations

- Compiler version and a permanent Playground permalink were not recorded.
- This is a Rust Playground run, not a local build or GitHub Actions execution.
- The module uses signed integer coefficients; it does not implement modular reduction by \(q\) or \(t\).
- These tests do not establish BFV encryption/decryption, ciphertext-noise correctness, cryptographic security, constant-time behavior, side-channel resistance, NTT compatibility, or performance.
- The tests are finite unit tests, not a general formal proof.

The module should be treated as validated exact-integer reference polynomial arithmetic for the cases tested, pending integration and broader testing.
