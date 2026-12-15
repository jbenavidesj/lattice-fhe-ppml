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

**Conclusion:** approved for the stated mathematical and implementation scope. The original audit concerns the five raw components produced by the tensor product of two three-component ciphertexts. The result remains conditional on valid input component bounds and the documented representative conventions.

A subsequent, separate five-component phase-lift oracle test evaluates two five-component inputs using the degree-four phase representation. This tests the corresponding phase-lift bound only; it does not test a complete five-by-five tensor multiplication or a nine-component output.

### Audit 2 — Documented BFV noise recurrence

The recurrence was reviewed for its separately accounted contributions, including pre-rounding error, phase-lift error, componentwise rounding, and the strict decoding margin.

The recurrence and helper functions provide conservative bounds under their stated hypotheses. The universal centered-component fallback may be very loose and can prevent certification of an otherwise valid concrete instance.

For the specified candidate generation support, the universal centered
component bound cannot be deterministically tightened over all supported
samples: the support includes s=u=1, and uniform a then makes each of c_0
and c_1 separately range over all of R_Q. This establishes the limitation
of the deterministic fallback, not a probabilistic failure estimate.
The finite oracle tests validate their sampled algebraic cases but do not
establish a tighter uniform component bound.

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

### Post-audit verification — 2026-12-14

After the original audit, the plaintext-product quotient bound was refined using the integrality of the coefficientwise quotient:
\[
K_{\mathrm{int}}=
\left\lfloor\frac{NM_1M_2+M_{12}}{t}\right\rfloor.
\]
The implementation and independent rational oracle were updated consistently. The following subsequent validation was completed successfully:

| Verification | Result |
|---|---:|
| Full `cargo test` | 164 unit tests and 1 integration test passed |
| Independent rational pre-rounding oracle | 153,600 combinations passed |
| Five-component phase-lift integer oracle | 972 samples; 1,889,568 coefficient checks passed |
| Zero-quotient intermediate-overflow regression | Passed |
| `cargo fmt --check` | Passed |
| `git diff --check` | Passed |

The five-component oracle used the finite test parameters N=2, t=3, Q=35, and S=2. It independently evaluated the integer phase-lift expression for pairs of samples and checked the resulting coefficient bounds. This is finite-corpus implementation evidence, not a proof for arbitrary parameters or inputs.

The full test command also completed its doc-test phase without failures. These results supersede the earlier statement that a full all-targets `cargo test` run had not been established. They do not retroactively change the historical results recorded above or establish a formal proof, complete scheme correctness, or cryptographic security.

## 3. Consolidated limitations

The audits retain the following boundaries:

1. There is no automatic circuit-wide noise ledger. Bounds must be transferred and justified by the caller.
2. The circuit-level audit did not establish an end-to-end test chaining multiple complete multiplications.
3. The universal centered-component fallback can be conservative enough to reject a sufficient-bound check without proving that a concrete ciphertext fails to decrypt.
4. The current verification results do not constitute a formal proof for all possible inputs, parameter sets, or circuit shapes.
5. These audits do not establish RLWE security, a complete security reduction, or final cryptographic parameters.
6. Key switching, relinearization, bootstrapping, and other unsupported operations are not covered by these conclusions.
7. At the time of the original audit, the executed tests were selected module tests, the independent pre-rounding integration test, and `cargo test --lib`. The full all-targets `cargo test` command had not yet been established as passing. The post-audit verification dated 2026-12-14, recorded above, subsequently established a passing full `cargo test` run.

## 4. Overall assessment

The five audits support the mathematical and implementation claims within their explicitly reviewed scope.

The original audit recorded 156 passing library unit tests. The subsequent verification dated 2026-12-14 recorded 164 passing unit tests and 1 passing integration test in the full `cargo test` run, alongside the independent rational pre-rounding oracle and the finite five-component phase-lift oracle. The multiprecision RNS tests and reference decryption tests provide additional evidence within their respective tested scopes.

The results justify continuing the Paper 1 arithmetic and correctness work while preserving the limitations above. They do not justify describing the repository as a complete, secure, or fully parameterized FHE scheme.

## 5. Related documentation

- `docs/doctoral_paper1_bfv_noise_recurrence.md`
- `docs/bfv_encryption_generation_spec.md`
- `docs/bfv_construction_foundations.md`
- `docs/arithmetic_validation_plan.md`
- `docs/fhe_integration_audit.md`
