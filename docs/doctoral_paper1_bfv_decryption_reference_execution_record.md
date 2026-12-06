# BFV Decryption Reference Execution Record

Date: 2026-12-05

## Scope

This record documents the user-reported Google Colab execution of the Rust reference module `src/bfv_decryption_reference.rs` in the thesis Paper 1 repository.

## Results reported

- Focused module tests: 5 passed, 0 failed.
- Full Rust test suite: 86 passed, 0 failed, 0 ignored.
- Documentation tests: 0 tests, 0 failures.
- Compiler: Rust toolchain installed in the Colab environment; the exact compiler version was not included in the supplied output.

## Coverage represented by the focused tests

- Two-component decryption phase agrees with an independent integer oracle.
- Three-component phase evaluation agrees with an independent integer oracle.
- Negacyclic secret-square wraparound uses the negative sign.
- Zero-secret reduction behaves as expected.
- Invalid shapes and moduli are rejected.

## Limitations

These tests validate the implemented arithmetic reference cases. They do not establish a complete BFV encryption/decryption implementation, a complete ciphertext multiplication and scale-and-round pipeline, relinearization, cryptographic security, constant-time behavior, or performance.

The full-suite result was supplied by the user from a Colab run. No GitHub Actions execution is claimed.
