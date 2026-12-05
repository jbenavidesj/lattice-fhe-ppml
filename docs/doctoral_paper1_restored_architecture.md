# Doctoral Paper 1 — restored research architecture and execution roadmap

## Identity and separation

This is the research plan for the doctoral thesis Paper 1:

**An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures**

The implementation target remains software on general-purpose processors. The title does not authorize FPGA, ASIC, or dedicated-hardware work.

This project is separate from the complementary publication, **“An Experimental RNS-BFV Implementation with Exact Integer-Lift Multiplication and Reproducible Correctness Audits.”** The two projects must not share manuscript identity, claims, experiment results, or silently imported parameter choices. The doctoral project may independently use an RNS-BFV architecture; that is not the same as copying the complementary paper's parameter set or experimental design.

## Restored architecture

The agreed doctoral architecture is a **leveled RNS-BFV core** with three principal optimization mechanisms:

1. **AsymRed:** an exact modular-arithmetic reduction optimization, subject to its proven operand and modulus constraints. It is not a noise-reduction technique.
2. **Explicit noise-budget management:** mathematically derived coefficient/noise bounds propagated through supported circuit operations.
3. **Lazy relinearization:** defer relinearization where algebraically and operationally valid, then measure its effects on runtime, memory, key-switching work, and noise.

A real refresh/bootstrapping mechanism is a separate experimental extension, not part of the initial leveled core and not a prerequisite for the first correct implementation. Any refresh-frequency or speedup claim (including the previously discussed 34% hypothesis) remains unsubstantiated until measured; it must not be presented as a result.

The central research contribution is not “implement BFV.” It is a mathematically specified and reproducibly evaluated RNS-BFV architecture that combines exact modular reduction, explicit noise-budget control, and a controlled lazy-relinearization strategy, with conventional arithmetic and immediate relinearization as baselines.

## Experimental design

Use a controlled ablation so that the contribution of each mechanism is identifiable:

| Configuration | Modular arithmetic | Relinearization policy |
|---|---|---|
| B0 | Conventional reference | Immediate |
| B1 | AsymRed where formally admissible | Immediate |
| B2 | Conventional reference | Lazy |
| B3 | AsymRed where formally admissible | Lazy |

Noise-budget management is recorded and enforced consistently across configurations; its effect is reported separately rather than conflated with modular-reduction speed.

Gadget-base choices are an independent experimental dimension. The previously discussed candidate set was \(B_g\in\{2^{22},2^{27},2^{32}\}\), but these are candidates for evaluation, not frozen choices. Their decomposition lengths, key sizes, key-switching costs, and noise effects must be derived for the independently selected parameter set.

Hold the ring dimension, total ciphertext modulus, plaintext modulus, distributions, circuit, compiler, and machine constant across each ablation comparison. If an implementation constraint forces a change, report it explicitly and do not compare the runs as if they were controlled.

Primary measurements:
- modular-reduction and base-conversion latency;
- NTT and polynomial-multiplication latency;
- total circuit-evaluation latency;
- memory use and evaluation-key size;
- key-switching/relinearization count and time;
- coefficientwise noise bound and remaining correctness margin;
- refresh/bootstrapping cost and frequency only in the separate extension.

No performance claim is valid without reproducible measurements and a documented baseline. The earlier 34% refresh-related figure is only a hypothesis, not an established improvement.

## Mathematical and implementation gates

Proceed in this order:

1. **Preserve and verify the arithmetic foundations already built.** The 29-test Rust Playground harness covers reference arithmetic, AsymRed, integer polynomial arithmetic, and generic modular polynomial arithmetic. It is not a BFV implementation or an RNS validation.
2. **Specify the RNS representation and exact CRT oracle.** Define pairwise-coprime limb moduli, their product, canonical/centered reconstruction, exact base conversion, and the bounds under which every conversion is valid. Do not reuse the complementary paper's values without an independent derivation.
3. **Prove AsymRed call-site admissibility.** For every limb modulus, prove its required form/range, operand bound, and correctness. Check compatibility with NTT requirements. If a limb cannot satisfy both sets of conditions, do not force AsymRed onto it; retain the conventional exact reduction for that limb or revise the architecture with a documented proof.
4. **Specify the leveled BFV variant.** Freeze the public-key convention, message embedding, encryption/decryption equations, ciphertext component layout, and RNS scale-and-round/base-conversion operations as one internally consistent variant.
5. **Derive noise and correctness bounds.** Include encryption, addition, tensor multiplication, scale-and-round, key switching, and relinearization. Track coefficientwise bounds and prove the decryption inequality for the selected variant.
6. **Specify gadget decomposition and lazy relinearization.** Prove the algebraic equivalence of deferred and immediate strategies, identify when a ciphertext may safely remain unrelinearized, and quantify the noise and component-count consequences.
7. **Implement NTT and BFV multiplication.** Validate against the exact polynomial/CRT reference path before optimization.
8. **Run security estimation.** Document the exact RLWE/RNS setting, distributions, estimator version, assumptions, and classical/quantum estimates before claiming a security level.
9. **Benchmark the ablations.** Only after correctness and security gates are met, run controlled experiments and report all measurements and limitations.
10. **Treat refresh as a separate extension.** Specify and validate it independently; do not merge speculative refresh benefits into the leveled-core claims.

## Current repository artifacts and their correct status

- `asymred.rs`: verified scalar reduction component under its stated restricted modulus and input domain; not yet integrated into BFV.
- `arithmetic_reference.rs`: exact integer reference operations; not ciphertext arithmetic.
- `polynomial.rs`: exact integer negacyclic polynomial reference layer.
- `modular_polynomial.rs`: generic single-modulus modular polynomial reference layer; not an RNS representation.
- `integration_test_playground.rs`: integrated module-level test harness; 29 tests reported passing by the user in Rust Playground. This is not `cargo test`, not an RNS test, and not end-to-end BFV validation.
- `bfv_construction_foundations.md` and `bfv_decryption_correctness.md`: preliminary mathematical notes. They must be specialized to the chosen RNS-BFV variant before implementation; the single-modulus scale-and-round derivation must not be treated as a complete RNS base-conversion proof.
- `parameter_specification.md`: working document to be aligned with this restored architecture. All exact moduli, ring dimension, distributions, and security targets remain subject to independent derivation.

## Immediate next task

Stop adding generic arithmetic modules. The next task is to specify the RNS arithmetic layer and exact CRT reference oracle, including the relationships among the limb moduli, total modulus, NTT roots, and AsymRed's admissible modulus form. This is the necessary bridge between the already tested scalar arithmetic and the leveled RNS-BFV construction.

No GitHub Actions are to be run without the user's explicit permission.
