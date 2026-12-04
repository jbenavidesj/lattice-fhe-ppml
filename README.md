# Criptografía Homomórfica basada en retículos
## Research repository

This repository is associated with an ongoing independent research project on lattice-based cryptography, with fully homomorphic encryption (FHE) as its central doctoral research topic.

**Researcher:** Juan Benavides J.  
**Research profile:** Independent Researcher — Cryptography & Cybersecurity  
**Status:** Research in progress

## Research scope

The central objective is to investigate lattice-based constructions for homomorphic encryption, including their mathematical foundations, correctness conditions, implementation, and evaluation.

Related topics may include:

- Ring- and module-based lattice constructions;
- Learning With Errors (LWE) and Ring-LWE assumptions;
- polynomial arithmetic and Number Theoretic Transform (NTT) methods;
- noise growth, modulus management, and correctness analysis;
- efficient software implementation and reproducible evaluation;
- security analysis and implementation limitations.

The scope and claims of each construction will be stated in the corresponding research manuscript. No security level, performance improvement, constant-time property, or hardware advantage is claimed unless supported by completed analysis and reproducible evidence.

## Mathematical setting

A relevant algebraic setting for some ring-based constructions is

\[
R_q = \mathbb{Z}_q[X]/(X^n+1),
\]

where the choice of polynomial degree, modulus, and ring structure depends on the construction under study. A simplified LWE relation is

\[
\mathbf{b}=\mathbf{A}\mathbf{s}+\mathbf{e}\pmod q.
\]

These expressions provide background notation only; they do not by themselves define a complete encryption scheme or establish its correctness or security.

## Research materials and implementation status

This repository currently serves as a research overview. The directory structure and implementation components described in future plans are not represented as completed source code unless the corresponding files are present in the repository.

Planned or proposed implementation work may include polynomial arithmetic, modular reduction, cryptographic utilities, testing, and benchmarking. Experimental results will be reported only after the relevant implementation, test records, and evaluation procedures are available.

## Relationship to publications

The doctoral research programme includes the planned article:

*An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures.*

That title identifies a planned research article; this README is not the article manuscript and does not claim that the manuscript or its experiments are contained in this repository.

The following publication is separate and complementary to the doctoral research programme:

*An Experimental RNS-BFV Implementation with Exact Integer-Lift Multiplication and Reproducible Correctness Audits.*

It was submitted to *IEEE Transactions on Computers* (Manuscript ID: **TC-2026-11-1363**) and is maintained in its own repository: https://github.com/jbenavidesj/paper-1-rns-bfv. It should not be confused with the doctoral thesis manuscript or treated as its substitute.

Other complementary projects and manuscripts are maintained separately and should be identified as such in their own records.

## Academic context

The doctoral proposal is identified as **«Criptografía Homomórfica basada en retículos»**. The broader research programme may connect FHE with related lattice-based topics, but this repository does not change the proposal's title or redefine the scope of the thesis.

Any institutional pathway, eligibility, or supervision status is subject to confirmation by the relevant university and department.

## Reproducibility and reporting

For each completed experiment, the project should preserve:

- source code and exact revision;
- parameter definitions and configuration;
- build and execution instructions;
- test outputs and raw measurements;
- hardware and software environment;
- limitations and assumptions.

No benchmark values are presented here as measured results. Any future performance tables must distinguish measured results from targets or estimates.

## License

A license applies only if the corresponding license file is present in this repository.