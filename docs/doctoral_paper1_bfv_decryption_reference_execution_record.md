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


## Follow-up integration result: nonzero components and secret

Date: 2026-12-05

The user subsequently reported a second toy integration test in
`src/bfv_tensor_scale_round.rs`:

- Test: `toy_tensor_scale_round_decrypts_with_nonzero_components_and_secret`.
- Result: 1 passed, 0 failed.
- Fixture: Q=35, t=3, P=221, N=2, secret s=1+X; both input ciphertexts have nonzero c0 and c1 components.
- The three scaled tensor components were reconstructed in Q and passed to the three-component phase decoder.
- Expected plaintext product was recovered.

The user also reported the complete suite at 88 passed, 0 failed, 0 ignored; documentation tests: 0 tests, 0 failures.

This remains a small deterministic toy fixture. It does not establish correctness for arbitrary ciphertext components, secrets, parameters, or a complete BFV multiplication implementation. In particular, componentwise rounding errors must still be analyzed after multiplication by s and s^2 in the decryption phase.


## Deterministic differential corpus result

Date: 2026-12-05

The user reported the following Colab results for
`deterministic_differential_tensor_decryption_corpus`:

- 80 deterministic combinations checked across five nonzero secret polynomials,
  four left messages, and four right messages.
- Both ciphertext components were nonzero in the constructed inputs.
- Signed message coefficients and negacyclic wraparound were included.
- Every decoded product matched an independent negacyclic product modulo t=3.
- Focused test: 1 passed, 0 failed.
- Full suite: 89 passed, 0 failed, 0 ignored; documentation tests: 0 failures.

This is evidence for the tested toy domain only. It is not a proof for arbitrary
parameters or ciphertexts. In particular, a general bound is still needed for
the weighted componentwise rounding error in the decryption phase.
