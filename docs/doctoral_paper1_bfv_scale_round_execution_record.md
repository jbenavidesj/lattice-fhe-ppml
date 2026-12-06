# BFV Exact Scale-and-Round Reference — Execution Record

**Date:** 2026-12-05  
**Project:** Doctoral thesis Paper 1 — *An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures.*

## Scope

This record documents the user-reported Rust test execution for the exact BFV scale-and-round reference module `src/bfv_scale_round.rs` and its arbitrary-width integer dependencies in `src/big_uint32.rs`.

The implementation is an exact, multiprecision reference/oracle for the scale-and-round operation. It is not presented as an optimized RNS implementation, a complete BFV multiplication pipeline, or a production-ready cryptographic implementation.

## User-reported test results

The user ran the focused and complete Rust test suites in the repository:

| Command / suite | Result |
|---|---:|
| `cargo test big_uint32 -- --nocapture` | 13 passed, 0 failed |
| `cargo test bfv_scale_round -- --nocapture` | 6 passed, 0 failed |
| `cargo test -- --nocapture` | 71 passed, 0 failed |
| Doc-tests | 0 passed, 0 failed |

The full suite reported **71 passed; 0 failed; 0 ignored**.

## What these tests cover

- Arbitrary-width unsigned multiplication and division, including values exceeding 128 bits.
- Exact reconstruction and scale-round comparison against signed-integer test oracles.
- Positive and negative halfway rounding cases, using the module's specified ties-away-from-zero convention.
- Rejection of insufficient auxiliary-modulus range, noncanonical residues, coefficients outside the declared tensor bound, and non-coprime combined bases.

## Limitations

These tests do not establish:
- an efficient limb-wise RNS scale-and-round implementation;
- a complete BFV multiplication, relinearization, key-switching, or evaluation path;
- cryptographic security, constant-time behavior, side-channel resistance, or performance;
- correctness for parameter sets beyond the tested cases and the explicit validation conditions implemented by the reference.

The test output was supplied by the user on 2026-12-05. No GitHub Actions run is claimed by this record.
