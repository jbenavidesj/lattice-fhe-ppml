# An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures

## Exclusive identity — doctoral thesis Paper 1

This repository is dedicated exclusively to doctoral thesis Paper 1:

**An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures**

It is separate from the complementary publication **“An Experimental RNS-BFV Implementation with Exact Integer-Lift Multiplication and Reproducible Correctness Audits.”** Results, parameter choices, manuscript text, and claims from that publication must not be imported into this project without independent derivation and validation.

The implementation target is software on general-purpose processors. FPGA, ASIC, and dedicated-hardware implementation are outside the agreed scope.

**Research profile:** Independent Researcher — Cryptography & Cybersecurity  
**Status:** Research in progress

## Research objective

The project investigates a mathematically justified and reproducibly evaluated lattice-based FHE construction, using exact-integer BFV-family arithmetic as its current construction direction.

Research areas include exact modular arithmetic, RNS/CRT representation, admissible modular-reduction optimizations, explicit noise-budget management, and relinearization strategies. These are research objectives; they are not claims that all corresponding mechanisms have been implemented.

The repository currently provides arithmetic and BFV/RNS reference components. It does **not** yet constitute a complete, secure, end-to-end FHE implementation.

## Cargo package and active library

The Cargo package is named `lattice-fhe-ppml`, uses Rust edition 2021, and declares its library entry point as `src/lib.rs` in `Cargo.toml`.

The active library exports these modules:

- `big_uint32`
- `bfv_decryption_reference`
- `bfv_encryption_reference`
- `bfv_noise_bounds`
- `bfv_scale_round`
- `bfv_tensor_scale_round`
- `bfv_modular_tensor_scale_round`
- `rns_exact_base_extension`
- `rns_extended_tensor`
- `rns_multiprecision_base_extension`
- `rns_negacyclic_tensor`

Files elsewhere in the repository are not part of the active Cargo library merely because they exist in the repository. In particular, the root-level `lib.rs` must not be described as the Cargo entry point unless `Cargo.toml` is changed accordingly.

## Verification evidence and test-count status

A source-level inspection of the current package identified 147 test annotations in the active source modules and 4 integration-test annotations under `tests/`, for a static count of 151 test annotations.

**This is a static source count, not a test execution result.** It does not establish that all tests compile or pass in the current revision. A fresh `cargo test` run, with its revision, environment, command, and complete output recorded, is required before reporting a current passing-test total.

Earlier documentation reported 156 passing tests and successful formatting/whitespace checks. Those historical figures are not treated here as verified results for the current revision because the earlier audit contained an incorrect description of the Cargo library entry point and the reported run has not been reproduced as part of this documentation update.

The reference benchmark in `examples/paper1_reference_bench.rs` measures selected arithmetic components. It must not be presented as end-to-end FHE performance or as proof of superiority over another implementation.

## Important limitations

The repository does not yet establish:

- complete, production-grade key generation and encryption;
- a production NTT implementation;
- functional key switching or relinearization;
- complete leveled-FHE evaluation of application circuits;
- a concrete BFV parameter set with a recognized security estimate;
- a security proof or recognized security estimate;
- constant-time execution or side-channel resistance;
- bootstrapping or a complete refresh mechanism.

Reference encryption/decryption arithmetic and symbolic noise analyses must not be confused with a complete cryptographic key-generation, encryption, or end-to-end evaluation pipeline.

## Research and evidence principles

- Justify every design choice specifically for this doctoral Paper 1.
- Keep this project separate from the complementary publication.
- Distinguish plaintext no-wrap bounds from ciphertext decryption correctness.
- State the assumptions and input bounds for every mathematical result.
- Separate source-level test counts, executed unit tests, integration tests, end-to-end tests, benchmarks, and security evidence.
- Do not claim speedups, security, constant-time behavior, or side-channel resistance without corresponding evidence.
- Record source revision, commands, environment, parameters, outputs, and limitations for reproducibility.
- Do not run GitHub Actions without explicit authorization.

## Package and license

The Cargo package declares the MIT license in `Cargo.toml`. Interpret the repository's licensing status consistently with that declaration and any accompanying license file.
