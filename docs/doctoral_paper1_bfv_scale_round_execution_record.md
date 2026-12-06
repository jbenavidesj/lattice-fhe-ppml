# BFV Exact Scale-and-Round Reference — Execution Record

**Date:** 2026-12-05  
**Project:** Doctoral thesis Paper 1 — *An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures.*

## Scope

This record documents the user-reported Rust test execution for the exact BFV scale-and-round reference module `src/bfv_scale_round.rs`, its arbitrary-width integer dependencies, and its integration with the QP tensor reference.

The implementation is an exact, multiprecision reference/oracle. It is not an optimized RNS implementation or a complete production BFV pipeline.

## Rounding convention

The reference uses
\\[
R(x)=\\lfloor x+1/2\\rfloor,
\\]
so exact half ties are resolved toward positive infinity. This convention satisfies integer-translation equivariance:
\\[
R(x+n)=R(x)+n,\\qquad n\\in\\mathbb Z.
\\]

The test oracle was updated to use Euclidean division consistently with this rule. A dedicated test checks half ties and another checks translation equivariance under an integer shift corresponding to a Q-lift shift.

## User-reported test results

After synchronizing commit `40ff1bc7c488de8707af0060df545cc96fbadbc3`, the user reported:

| Command / suite | Result |
|---|---:|
| `cargo test bfv_scale_round -- --nocapture` | 7 passed, 0 failed |
| `cargo test bfv_tensor_scale_round -- --nocapture` | 3 passed, 0 failed |
| `cargo test -- --nocapture` | 81 passed, 0 failed, 0 ignored |
| Doc-tests | 0 passed, 0 failed |

The full suite reported **81 passed; 0 failed; 0 ignored**.

## What these tests cover

- Exact scale-round comparison against a signed-integer oracle.
- Positive and negative halfway cases under the ties-toward-positive-infinity rule.
- Integer-translation equivariance for the scalar scale-round operation.
- QP tensor integration against a direct integer oracle in the documented toy case.
- Rejection of invalid ranges, noncanonical residues, coefficients outside declared bounds, and invalid/non-coprime bases.
- Regression coverage for the existing arbitrary-width arithmetic and RNS reference modules.

## Limitations

These results do not establish:
- a complete BFV encryption/decryption implementation;
- a proof of the full decryption-phase/noise recurrence;
- efficient RNS base conversion or NTT implementation;
- constant-time behavior, side-channel resistance, or cryptographic security;
- production performance or speedup;
- correctness beyond the tested cases and explicit mathematical preconditions.

Translation equivariance is established for the tested scalar rounding operation. Its compatibility with every stage of the complete BFV phase/decryption construction remains a separate mathematical and implementation obligation.

Execution was performed by the user in Google Colab; no GitHub Actions run is claimed.
