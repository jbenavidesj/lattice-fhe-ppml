# Doctoral Paper 1 — current research architecture and execution roadmap

## Identity and separation

This document describes the research architecture for:

**An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures**

The implementation target is software on general-purpose processors. FPGA, ASIC, and dedicated-hardware work are outside the agreed scope.

This project is distinct from the complementary publication **“An Experimental RNS-BFV Implementation with Exact Integer-Lift Multiplication and Reproducible Correctness Audits.”** Any shared mathematical technique must be independently justified for this doctoral paper. Parameters, experimental results, manuscript text, and claims must not be silently transferred between the two works.

## Research direction

The current construction direction is an exact-integer, BFV-family leveled FHE architecture.

The intended research mechanisms are:

1. Exact modular arithmetic and RNS/CRT representation.
2. Modular-reduction optimization, including AsymRed only at formally admissible call sites.
3. Explicit coefficient and noise-bound propagation through supported operations.
4. A mathematically specified multiplication and scale-and-round path.
5. Eventual key switching and a controlled relinearization strategy, including investigation of deferred relinearization where valid.

Bootstrapping or refresh remains a separate extension. It is not implemented by the reference arithmetic modules and is not part of the currently validated functionality.

## Current implementation architecture

The Cargo library exposes its root-level `lib.rs` and currently contains the following reference layers.

### Arithmetic foundations

- Exact integer arithmetic and polynomial reference operations.
- Generic single-modulus modular polynomial operations.
- Negacyclic polynomial multiplication over RNS limbs.
- Checked scalar modular reduction through AsymRed under its documented restrictions.

### Exact RNS and CRT reference path

- Multiprecision integer support through `big_uint32`.
- Exact centered reconstruction and base extension.
- Negacyclic tensor operations over RNS limbs.
- Extended Q/P basis tensor-product construction.
- Exact Q/P reconstruction, scale-and-round, and reduction back to Q residues.

The Q/P reference path uses explicit basis validation and documented range conditions. The integrated path constructs Q and P representations from common centered integer representatives. Generic interfaces that accept independently supplied Q/P residues retain caller-side consistency preconditions.

These components are exact arithmetic references. They are not evidence of a production NTT or a complete optimized BFV multiplication pipeline.

### BFV reference and analysis layer

- Reference decryption arithmetic for two- and three-component ciphertext representations.
- Symbolic encryption-phase error analysis under candidate distributions and support bounds.
- Addition, tensor-product, phase-lift, rounding, and decoding-margin bound helpers.
- Documentation of the additional lift and plaintext scale discrepancies that arise in multiplication.

The construction and noise documents remain conditional on their stated distributions, representative conventions, component bounds, and circuit assumptions. They do not replace a complete implementation or a concrete parameter proof.

## Current verification evidence

The latest reported native Rust library test run completed with:

- 156 tests passed;
- 0 failed;
- `cargo fmt --check` passed;
- `git diff --check` passed.

The reported benchmark example measures selected reference operations, including RNS negacyclic tensor multiplication, multiprecision base extension, and integrated Q/P tensor-product plus scale-and-round.

These are module/reference-path measurements. They are not end-to-end FHE benchmarks and do not establish a speedup over a conventional BFV implementation.

## Current limitations

The repository does not yet establish:

- complete key generation and encryption;
- a production NTT implementation;
- functional key switching or relinearization;
- a complete leveled BFV evaluator for application circuits;
- an end-to-end encrypted workload with a complete correctness argument;
- a concrete parameter set with a recognized security estimate;
- constant-time or side-channel-resistant execution;
- bootstrapping or refresh.

The existence of decryption-reference code does not imply that key generation and encryption are implemented. The existence of noise-bound helpers does not imply that every circuit operation has a validated bound ledger. The existence of a Q/P multiplication reference path does not imply a complete BFV multiplication and relinearization implementation.

## Execution roadmap

Proceed through the following gates without adding unrelated generic arithmetic modules.

1. **Consolidate the construction specification.** Reconcile the public-key convention, secret and error distributions, plaintext embedding, ciphertext representation, decryption equation, and supported operations.
2. **Freeze a candidate parameter architecture.** Select ring dimension, plaintext modulus, ciphertext modulus or RNS basis, and any transform requirements from a declared workload and independent security analysis.
3. **Close the correctness analysis.** Derive and validate the node-by-node plaintext and ciphertext bounds for the intended circuit family, including multiplication lifts, scale-and-round, and all required component bounds.
4. **Prove optimization admissibility.** Establish the exact operand and modulus conditions for every AsymRed call site. Do not force the optimization onto incompatible moduli.
5. **Implement missing construction operations.** Specify and implement key generation, encryption, and the missing evaluation-key mechanisms under one consistent BFV variant.
6. **Implement and validate the transform path.** If NTT is selected, specify roots, transform conventions, inverse scaling, and per-modulus compatibility. Differentially validate against the exact reference path.
7. **Implement relinearization and evaluate deferred strategies.** Specify gadget decomposition, evaluation keys, key-switching errors, component growth, and correctness conditions before benchmarking policy differences.
8. **Complete end-to-end validation.** Evaluate declared encrypted workloads and compare decrypted outputs with independent exact-integer oracles.
9. **Estimate security.** Document the precise RLWE setting, distributions, parameter set, estimator version, assumptions, and classical/quantum estimates before making security claims.
10. **Run controlled performance experiments.** Use reproducible baselines and ablations only after the relevant correctness and security gates are met.
11. **Consider bootstrapping separately.** Specify, implement, and validate it as a distinct extension rather than implying it exists in the current core.

## Experimental discipline

Hold the ring dimension, modulus architecture, plaintext modulus, distributions, circuit, compiler, and machine constant when comparing optimization variants. Report any unavoidable differences.

Measure only what the implementation actually performs. Component latency, memory use, evaluation-key size, noise bounds, and complete circuit latency are distinct metrics.

No speedup, refresh-frequency reduction, or security claim is established by the current reference tests or benchmark example.

## Repository governance

Every new artifact must directly support this doctoral Paper 1. Do not merge the complementary publication into this repository. Do not claim complete FHE, security, constant-time behavior, or production readiness without corresponding implementation and evidence.

No GitHub Actions execution is authorized by this roadmap unless the researcher explicitly requests it.
