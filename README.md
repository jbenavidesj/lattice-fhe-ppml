# An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures

## Exclusive identity — doctoral thesis Paper 1

This repository is dedicated exclusively to the doctoral thesis Paper 1:

**An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures**

It is separate from the complementary publication **“An Experimental RNS-BFV Implementation with Exact Integer-Lift Multiplication and Reproducible Correctness Audits.”** Manuscript text, experimental results, parameter choices, and claims from that publication must not be imported into this project without independent derivation and validation.

All work targets software on general-purpose processors. FPGA, ASIC, and dedicated-hardware implementation are outside the agreed scope.

**Research profile:** Independent Researcher — Cryptography & Cybersecurity  
**Status:** Research in progress

## Research objective

The project investigates a mathematically justified and reproducibly evaluated lattice-based FHE construction, using exact-integer BFV-family arithmetic as its current construction direction.

The research investigates exact modular arithmetic, RNS/CRT representation, admissible modular-reduction optimizations, explicit noise-budget management, and eventual relinearization strategies. These are research objectives, not claims that all corresponding mechanisms have been implemented.

The repository currently provides a collection of exact arithmetic and BFV/RNS reference components. It does **not** yet constitute a complete, secure, end-to-end FHE implementation.

## Current implementation status

The Rust package is named `lattice-fhe-ppml`, uses edition 2021, and exposes its library through the root-level `lib.rs`.

The implemented reference components include:

- `arithmetic_reference`: exact-integer arithmetic reference operations.
- `polynomial` and `modular_polynomial`: integer and single-modulus negacyclic polynomial reference operations.
- `asymred`: scalar modular-reduction routine under its proven modulus and operand restrictions.
- `bfv_decryption_reference`: reference decryption arithmetic for two- and three-component ciphertext representations.
- `bfv_noise_bounds`: symbolic and checked arithmetic helpers for encryption, multiplication, phase-lift, rounding, and decoding-margin bounds.
- `bfv_scale_round`: exact centered reconstruction and scale-and-round reference operations.
- `bfv_tensor_scale_round`: integrated Q/P tensor-product and scale-and-round reference path.
- `rns_negacyclic_tensor`: negacyclic tensor arithmetic over RNS limbs.
- `rns_multiprecision_base_extension`: exact centered base extension using multiprecision CRT reconstruction.
- `rns_extended_tensor`: Q/P extended-basis tensor-product reference path.
- `big_uint32`: multiprecision unsigned-integer arithmetic used by the exact reconstruction path.

The repository also contains construction specifications, correctness and noise analyses, execution records, and a reference benchmark example.

## Verification evidence

The current recorded native library test suite contains **156 passing tests**, with no failures in the reported run. Formatting validation (`cargo fmt --check`) and whitespace validation (`git diff --check`) also passed in the reported validation.

These results establish the tested behavior of the included reference modules and their documented input conditions. They do not establish complete BFV functionality, cryptographic security, or production readiness.

The reference benchmark in `examples/paper1_reference_bench.rs` measures selected arithmetic components. Its results must not be presented as end-to-end FHE performance or as proof of superiority over another implementation.

## Important limitations

The repository does not yet establish:

- a complete key-generation and encryption implementation;
- a production NTT implementation;
- functional key switching or relinearization;
- complete leveled-FHE evaluation of application circuits;
- a concrete, security-estimated BFV parameter set;
- a security proof or recognized security estimate;
- constant-time execution or side-channel resistance;
- bootstrapping or a complete refresh mechanism.

The symbolic construction and noise documents are specifications and analyses. They must not be confused with executable key-generation, encryption, or end-to-end evaluation code.

## Research and evidence principles

- Justify every design choice specifically for this doctoral Paper 1.
- Keep this project separate from the complementary publication.
- Distinguish plaintext no-wrap bounds from ciphertext decryption correctness.
- State the assumptions and input bounds for every mathematical result.
- Separate reference arithmetic tests, module-level tests, end-to-end tests, benchmarks, and security evidence.
- Do not claim speedups, security, constant-time behavior, or side-channel resistance without corresponding evidence.
- Record source revision, commands, environment, parameters, outputs, and limitations for reproducibility.
- Do not run GitHub Actions without explicit authorization.

## Package and license

The Cargo package declares the MIT license in `Cargo.toml`. The repository's licensing status should be interpreted consistently with that declaration and any accompanying license file.
