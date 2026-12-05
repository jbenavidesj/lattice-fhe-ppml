# Rust execution record: multiprecision RNS base extension

**Project:** Doctoral thesis Paper 1  
**Harness:** `tools/rust_playground/doctoral_paper1_rns_multiprecision_harness.rs`  
**Modules:** `src/big_uint32.rs` and `src/rns_multiprecision_base_extension.rs`  
**Execution environment:** Rust Playground  
**Execution date:** 2026-12-05  
**Test mode:** `Test`

## User-reported execution result

```text
test result: ok. 18 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## What this execution establishes

The combined harness passed all 18 unit tests: 10 for the 32-bit-limb multiprecision arithmetic and 8 for the exact centered RNS base-extension reference implementation.

The RNS tests cover:
- exhaustive small centered-interval comparison against an integer oracle;
- the even-product midpoint convention;
- reconstruction with a source product exceeding 128 bits and a negative centered representative;
- target moduli that share a factor with a source modulus;
- rejection of non-coprime source bases;
- rejection of noncanonical residues;
- rejection of residue-count mismatch;
- rejection of invalid target moduli.

## Scope and limitations

This is a successful unit-test execution of the reference implementation in the combined Rust Playground harness. It does not establish BFV scheme correctness, noise bounds, cryptographic security, constant-time behavior, NTT integration, or performance. Those require separate derivations, implementations, and tests.

**Status:** PASS — 18/18 unit tests.
