# Doctoral Paper 1 — Integrated RNS Reference Test Record

## Execution

- Date reported: 2026-12-05
- Environment: Rust Playground, Test mode
- Harness: `tools/rust_playground/doctoral_paper1_rns_multiprecision_harness.rs`
- Harness integration commit: `04637c70e3283f895a9bef971d0725f311450f0f`
- Result supplied by the researcher: **28 passed, 0 failed, 0 ignored**.
- The subsequent empty test target reported 0 tests and no failures.

## Test composition

| Module | Tests | Result |
|---|---:|---|
| `big_uint32` | 10 | Passed |
| `rns_multiprecision_base_extension` | 10 | Passed |
| `rns_negacyclic_tensor` | 8 | Passed |
| **Total** | **28** | **Passed** |

The run covered multi-limb unsigned arithmetic, exact centered multiprecision RNS base extension, and negacyclic polynomial multiplication independently in each RNS limb. The base-extension tests include centered-interval boundaries, an even-product midpoint, large source products, independent CRT golden vectors, deterministic boundary vectors, and input validation. The negacyclic tests include hand-calculated products, negative wraparound, comparison with a schoolbook integer oracle, independent RNS-limb operation, near-`u64::MAX` moduli, and invalid-input checks.

## Interpretation and limitations

This is a successful correctness-test run of the current reference harness for doctoral thesis Paper 1, titled **“An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures.”**

It does **not** establish:
- the complete BFV ciphertext tensor-product and scale-and-round pipeline;
- preservation of the required integer lift through an extended (QP) basis;
- the correctness of a full RNS BFV multiplication implementation;
- constant-time behavior, production cryptographic security, or performance improvements.

In particular, `rns_negacyclic_tensor` computes negacyclic multiplication modulo each individual limb. Its residues alone do not preserve the unreduced integer coefficient information needed to justify BFV scale-and-round. That requires a separately specified and tested extended-basis/reference path.

## Execution evidence

The 28-test output was provided by the researcher in the conversation on 2026-12-05. No GitHub Actions workflow was run for this record.
