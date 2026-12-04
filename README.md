# An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures

## Research repository

This repository supports an ongoing independent research project on lattice-based fully homomorphic encryption (FHE), focusing on mathematical foundations, correctness, implementation, and evaluation of constructions intended for resource-constrained hardware architectures.

**Researcher:** Juan Benavides J.  
**Research profile:** Independent Researcher — Cryptography & Cybersecurity  
**Status:** Research in progress

## Research scope

The research investigates lattice-based constructions for fully homomorphic encryption, including:

- Ring- and module-based lattice constructions;
- Learning With Errors (LWE) and Ring-LWE assumptions;
- polynomial arithmetic and Number Theoretic Transform (NTT) methods;
- noise growth, modulus management, and correctness analysis;
- implementation efficiency under resource constraints;
- reproducible evaluation and security analysis.

The exact construction, parameter choices, assumptions, and claims must be established in the research manuscript. No security level, performance improvement, constant-time property, or hardware advantage is claimed unless supported by completed analysis and reproducible evidence.

## Mathematical setting

A relevant algebraic setting for some ring-based constructions is

\[
R_q = \mathbb{Z}_q[X]/(X^n+1),
\]

where the polynomial degree, modulus, and ring structure depend on the construction under study. A simplified LWE relation is

\[
\mathbf{b}=\mathbf{A}\mathbf{s}+\mathbf{e}\pmod q.
\]

These expressions provide background notation only; they do not by themselves define a complete encryption scheme or establish its correctness or security.

## Research materials and implementation status

This repository currently serves as a research overview. The directory structure and implementation components described in future plans are not represented as completed source code unless the corresponding files are present in the repository.

Planned or proposed implementation work may include polynomial arithmetic, modular reduction, cryptographic utilities, testing, and benchmarking. Experimental results will be reported only after the relevant implementation, test records, and evaluation procedures are available.

## Relationship to the doctoral research programme

The title of this research article is:

**An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures**

It is the planned Paper 1 within the doctoral research programme. This README is a repository overview, not the article manuscript, and does not claim that the complete manuscript or its experiments are contained here.

The doctoral proposal concerns lattice-based homomorphic encryption. The article title above identifies this constituent research paper; it should not be confused with the title of the overall doctoral proposal.

## Separate complementary publication

The following publication is separate and complementary to the doctoral research programme:

*An Experimental RNS-BFV Implementation with Exact Integer-Lift Multiplication and Reproducible Correctness Audits.*

It was submitted to *IEEE Transactions on Computers* (Manuscript ID: **TC-2026-11-1363**) and is maintained in its own repository: https://github.com/jbenavidesj/paper-1-rns-bfv. It is not the doctoral programme's Paper 1 and should not be treated as a substitute for this research project.

Other complementary projects and manuscripts are maintained separately and should be identified as such in their own records.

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
