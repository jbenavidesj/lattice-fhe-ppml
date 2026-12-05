# An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures

## Exclusive project identity — doctoral thesis Paper 1

**This repository is dedicated exclusively to the doctoral thesis Paper 1:**

**An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures**

Every source file, mathematical derivation, design decision, test, benchmark, experiment, and research document in this repository belongs to this doctoral Paper 1 and must support its objectives.

**This repository is not the complementary publication** titled “An Experimental RNS-BFV Implementation with Exact Integer-Lift Multiplication and Reproducible Correctness Audits.” That publication is a separate work. Its manuscript, claims, results, experimental configurations, and parameter choices must not be merged into or silently imported into this doctoral project. Any technique considered here must be independently justified and validated for this doctoral Paper 1.

This scope rule is mandatory for all future work in this repository.

## Research identity and implementation scope

The project studies lattice-based fully homomorphic encryption. The agreed implementation target is **software on general-purpose processors**. The title's reference to resource-constrained hardware architectures does not authorize FPGA, ASIC, or dedicated-hardware implementation work; those directions are outside the agreed scope.

**Researcher:** Juan Benavides J.  
**Research profile:** Independent Researcher — Cryptography & Cybersecurity  
**Status:** Research in progress

## Research objective

The objective is to develop and evaluate an ultra-efficient lattice-based FHE scheme, with a mathematically justified construction and reproducible software evidence. The research must establish its own contribution rather than merely reimplement a standard scheme.

The current research direction uses BFV-family exact-integer homomorphic encryption as the construction basis. The doctoral design investigates exact modular arithmetic, RNS/CRT representation where independently justified, AsymRed under its proven admissibility conditions, explicit noise-budget management, and lazy relinearization. These are research directions to be derived, implemented, and evaluated; this README does not claim that a complete secure FHE scheme or any performance improvement has already been achieved.

## Research and evidence principles

- Every design choice must be justified specifically for this doctoral Paper 1.
- Do not import the complementary paper's parameters, results, text, or experimental claims.
- Keep plaintext no-wrap correctness distinct from ciphertext decryption correctness.
- Prove the applicable BFV/RNS correctness and noise bounds before making correctness claims.
- Establish security assumptions and parameter estimates before claiming a security level.
- Compare optimized components against appropriate conventional baselines using controlled, reproducible experiments.
- Distinguish mathematical reference tests, module-level tests, end-to-end FHE tests, and performance measurements.
- Do not claim constant-time behavior, side-channel resistance, security, or speedups without corresponding evidence.
- Do not run GitHub Actions unless the researcher explicitly authorizes it.

## Current repository components

- `asymred.rs`: scalar modular-reduction component, verified only for its stated modulus and input constraints; not by itself an FHE subsystem.
- `arithmetic_reference.rs`: exact-integer reference arithmetic.
- `polynomial.rs`: exact-integer negacyclic polynomial reference operations.
- `modular_polynomial.rs`: generic single-modulus modular polynomial reference operations; not an RNS implementation.
- `integration_test_playground.rs`: integrated Rust Playground test harness. The researcher reported 29 passing tests. This does not establish a native Cargo build, RNS correctness, end-to-end BFV functionality, security, or performance.
- `docs/doctoral_paper1_restored_architecture.md`: research architecture and execution roadmap for this doctoral Paper 1.
- `docs/parameter_specification.md`: working specification; concrete parameters remain open until justified.
- `docs/bfv_construction_foundations.md` and `docs/bfv_decryption_correctness.md`: preliminary mathematical notes that must be specialized to the selected doctoral construction before implementation claims.

The components above are supporting foundations for this doctoral Paper 1 only. Their existence must not be interpreted as evidence that the complete construction has been implemented.

## Reproducibility

Test and benchmark records must identify the source revision, exact commands and environment, complete output, parameter sets, and limitations. Rust Playground runs must be identified as such and must not be described as native Cargo tests or GitHub Actions runs.

## License

No license is declared by this README. The applicable licensing terms will be stated explicitly if and when a license is added.
