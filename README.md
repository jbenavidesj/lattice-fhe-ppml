# An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures

## Overview

This repository supports the doctoral research paper titled **An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures**.

The research concerns lattice-based fully homomorphic encryption (FHE), with an implementation focus on software running on general-purpose processors. The repository does not claim an FPGA, ASIC, or other dedicated-hardware implementation.

**Researcher:** Juan Benavides J.  
**Research profile:** Independent Researcher — Cryptography & Cybersecurity  
**Status:** Research in progress

## Research objective

The objective is to develop and evaluate a lattice-based FHE construction while addressing the mathematical conditions required for correctness and the practical constraints that arise in software implementation.

The research will document the construction, its assumptions, parameter selection, correctness analysis, implementation methodology, and experimental evaluation. Claims about efficiency, security, or performance will be made only when supported by analysis and reproducible evidence.

## Main research topics

- Lattice-based foundations for fully homomorphic encryption;
- algebraic structures and parameters used by the selected construction;
- encryption, homomorphic evaluation, and decryption correctness;
- noise growth and modulus management;
- computational and memory costs on general-purpose processors;
- software implementation and reproducible experimental evaluation;
- security assumptions, limitations, and threat considerations.

The final technical scope and methods will be established by the research itself. This overview does not assert a completed FHE construction, a proven security level, constant-time behavior, or measured performance results.

## Current repository contents

- `asymred.rs`: scalar reference implementation of the AsymRed modular-reduction routine, including input validation and Rust unit tests;
- `docs/asymred_proof.md`: correctness argument and integer-range bounds for the supported input domain.

The AsymRed routine is a supporting arithmetic component, not a complete FHE scheme. Its proof covers the stated mathematical input domain; it does not establish constant-time execution, side-channel resistance, FHE security, or performance.

The Rust unit tests in `asymred.rs` have been executed successfully in Rust Playground: **5 passed, 0 failed**. This was a browser-based Rust test run, not a native build on the researcher's local machine and not a GitHub Actions run. The exact compiler version and a shareable Playground permalink were not recorded. The execution details and complete output are preserved in [the Rust test record](docs/asymred_rust_test_record.md). An independent Python differential check was also performed separately; it is distinct from the Rust test execution.

## Reproducibility

The source file is self-contained and can be tested directly with the Rust compiler from the repository root:

```bash
rustc --test asymred.rs -O -o asymred_tests
./asymred_tests
```

A reproducible report should identify the source revision, parameter sets, compiler version, build and execution commands, test output, measurement environment, and known limitations. Measured results must be distinguished from estimates and proposed targets.

## License

No license is declared by this README. The applicable licensing terms will be stated explicitly if and when a license is added.
