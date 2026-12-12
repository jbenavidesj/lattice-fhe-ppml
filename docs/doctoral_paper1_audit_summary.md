# Doctoral Paper 1 — Consolidated Technical Audit Summary

**Date:** 2026-12-12
**Scope:** BFV arithmetic, noise bounds, RNS reconstruction, circuit-level propagation, and independent verification.

## 1. Purpose and scope

This document consolidates five technical audits of the current Paper 1 implementation and its supporting documentation.

The audits assess mathematical consistency, implementation correspondence, and the verification evidence actually executed. They do not establish a complete FHE construction, cryptographic security, or suitability of final cryptographic parameters.

The implementation target remains software on general-purpose processors. FPGA and ASIC implementations are outside this audit.

## 2. Audit results

| Audit | Subject | Result |
|---|---|---|
| 1 | Five-component phase-lift bounds | Approved |
| 2 | Complete BFV noise recurrence | Approved with conditions |
| 3 | RNS Q/P reconstruction | Approved within exact-reference implementation scope |
| 4 | Circuit-level bound propagation | Approved with documented limitations |
| 5 | Independent verification | Approved for the verifications executed |

### Audit 1 — Five-component phase-lift bounds

The five-component phase-lift analysis was reviewed for the tensor product of two three-component ciphertexts.

The analysis accounts for the additional components and the lift contribution. The corresponding implementation accepts component bounds for both inputs.

**Conclusion:** approved for the stated mathematical and implementation scope. The result remains conditional on valid input component bounds and the documented representative conventions.

### Audit 2 — Documented BFV noise recurrence

The recurrence was reviewed for its separately accounted contributions, including pre-rounding error, phase-lift error, componentwise rounding, and the strict decoding margin.

The recurrence and helper functions provide conservative bounds under their stated hypotheses. The universal centered-component fallback may be very loose and can prevent certification of an otherwise valid concrete instance.

**Conclusion:** approved with conditions. The bounds do not replace a complete encryption-generation specification, parameter selection, or security analysis.

### Audit 3 — RNS Q/P reconstruction

The exact reconstruction path was reviewed within the scope of the implemented multiprecision reference arithmetic.

The audit supports exact-reference reconstruction under the validated basis and input conditions. It does not establish the correctness of every possible RNS configuration or an approximate base-extension procedure.

**Conclusion:** approved within the exact-reference implementation scope.

### Audit 4 — Circuit-level bound propagation

The documented contract specifies how bounds are transferred between supported circuit operations. It distinguishes fresh-encryption error from errors resulting from homomorphic operations.

The implementation provides individual bound and margin helpers, but does not maintain an automatic circuit-wide noise ledger or verify the provenance of caller-supplied bounds.

Addition/subtraction wrap contributions and the validity of successor-node bounds remain caller responsibilities under the documented contract. A dedicated end-to-end test chaining multiple complete multiplications was not established by this audit.

**Conclusion:** approved with documented limitations. These limitations are not, by themselves, evidence of an arithmetic defect.

### Audit 5 — Independent verification

The following verification commands were executed successfully:

| Verification | Result |
|---|---:|
| Independent rational oracle for pre-rounding bounds | 153,600 combinations passed |
| Multiprecision RNS base-extension module tests | 12 passed |
| BFV reference decryption module tests | 5 passed |
| Complete library unit-test suite (`cargo test --lib`) | 156 passed |
| Formatting check (`cargo fmt --check`) | Passed |
| Whitespace/error check (`git diff --check`) | Passed |
| Git working tree after validation | Clean; branch synchronized with origin/main |

All executed tests reported zero failures.

The exhaustive pre-rounding oracle was run separately using:

`cargo test --test bfv_pre_rounding_exhaustive -- --nocapture`

The module-specific checks and the library suite were also run separately.

**Conclusion:** approved for the independent verifications executed. This is implementation and test evidence, not a formal proof of all possible inputs or cryptographic security.

## 3. Consolidated limitations

The audits retain the following boundaries:

1. There is no automatic circuit-wide noise ledger. Bounds must be transferred and justified by the caller.
2. The circuit-level audit did not establish an end-to-end test chaining multiple complete multiplications.
3. The universal centered-component fallback can be conservative enough to reject a sufficient-bound check without proving that a concrete ciphertext fails to decrypt.
4. The current verification results do not constitute a formal proof for all possible inputs, parameter sets, or circuit shapes.
5. These audits do not establish RLWE security, a complete security reduction, or final cryptographic parameters.
6. Key switching, relinearization, bootstrapping, and other unsupported operations are not covered by these conclusions.
7. The executed tests were selected module tests, the independent pre-rounding integration test, and `cargo test --lib`. The full all-targets `cargo test` command was not established as passing by this audit record.

## 4. Overall assessment

The five audits support the mathematical and implementation claims within their explicitly reviewed scope.

The strongest verification evidence consists of the independent rational pre-rounding oracle, the multiprecision RNS tests, the reference decryption tests, and the 156 passing library unit tests.

The results justify continuing the Paper 1 arithmetic and correctness work while preserving the limitations above. They do not justify describing the repository as a complete, secure, or fully parameterized FHE scheme.

## 5. Related documentation

- `docs/doctoral_paper1_bfv_noise_recurrence.md`
- `docs/bfv_encryption_generation_spec.md`
- `docs/bfv_construction_foundations.md`
- `docs/arithmetic_validation_plan.md`
- `docs/fhe_integration_audit.md`
