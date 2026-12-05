# Integrated Rust Playground test record

## Scope

This record documents the user-reported integrated execution of `integration_test_playground.rs`. The harness brings the three current source modules together in one Rust Playground test target:

- `asymred`: scalar modular-reduction reference routine;
- `arithmetic_reference`: exact-integer Horner evaluation and negacyclic multiplication;
- `polynomial`: fixed-dimension exact-integer polynomial operations.

This is an integrated module-level test harness. It is not a `cargo test` execution of the repository crate and does not constitute a BFV implementation.

## Execution environment

- Environment: Rust Playground
- Mode selected: Test
- Build profile: Release (as specified in the harness instructions)
- Rust compiler version: not recorded
- Execution date: 2026-12-04
- Execution performed by the user; final test summary transcribed as reported.

## Reported test summary

```text
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The first summary confirms that all 18 integrated unit tests passed. The subsequent zero-test summary is a separate test target with no tests; it does not negate or reduce the 18 passing tests.

## What this execution supports

For the source snapshot embedded in the harness and the cases exercised, the integrated test run supports that:

1. The AsymRed reference tests pass, including parameter/domain validation, boundary cases, and deterministic randomized comparison against the canonical remainder operation.
2. The exact-integer arithmetic reference tests pass, including Horner evaluation, reference values, negacyclic multiplication, structural identities, shape validation, and checked-overflow cases.
3. The polynomial module tests pass, including construction, fixed-dimension preservation, addition, subtraction, negacyclic multiplication, dimension mismatch rejection, and checked-overflow reporting.
4. The three modules and their unit-test code coexist in the same Rust Playground test harness without a reported test failure.

## Limitations

- The complete compiler output and compiler version were not retained in this record.
- The user previously reported dead-code warnings in the compilation output. Those warnings are not test failures; the final reported test summary is successful.
- This was a single-file Rust Playground harness assembled from the module sources. It does not verify the repository's actual Cargo package layout or replace running `cargo test` against the crate.
- It does not establish BFV key generation, encryption, decryption, ciphertext multiplication, relinearization, noise-budget correctness, cryptographic security, constant-time behavior, side-channel resistance, NTT compatibility, or performance.
- The test result is finite empirical evidence, not a formal proof of the modules' correctness for all inputs.

The current status should therefore be described as **18 integrated Rust unit tests passing in the Playground harness**, with actual Cargo-crate compilation and BFV integration still pending.
