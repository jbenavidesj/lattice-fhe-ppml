# Doctoral FHE parameter specification — working draft

## Purpose and status

This document records the current design baseline for the doctoral Paper 1 project. It is not a finalized cryptographic parameter set. Items marked **open** must be resolved before implementation or security claims are made.

The project targets software on general-purpose processors. It is distinct from the complementary RNS-BFV publication.

## 1. Selected arithmetic semantics and scheme

**Selected direction: exact-integer FHE, with BFV as the primary construction.**

BGV remains a possible alternative for a later, limited technical comparison. It is not a second implementation target at this stage. CKKS is not part of the current scope because it provides approximate rather than exact arithmetic semantics and would broaden the project.

The choice of BFV provides a concrete basis for studying exact modular arithmetic, decryption correctness, and noise growth under homomorphic operations. This selection does not by itself establish a secure or complete FHE construction; the full parameter set, distributions, correctness analysis, and security estimate remain to be specified.

## 2. Polynomial ring baseline

The previously discussed ring is the negacyclic polynomial ring

\[
R_q = \mathbb{Z}_q[X]/(X^N+1).
\]

The polynomial degree \(N\) is intended to be a power of two. Exact \(N\) remains **open**.

## 3. Previously discussed reference points

The earlier project discussions included these illustrative points:

| Polynomial degree | Approximate modulus bit length | Status |
|---:|---:|---|
| \(N=4096\) | \(\log_2 q\approx109\) | Reference point only |
| \(N=8192\) | \(\log_2 q\approx218\) | Reference point only |

These are not exact moduli, do not specify prime factors or an RNS basis, and do not establish a security level. They must not be treated as finalized BFV parameters or imported from the separate complementary RNS-BFV paper.

## 4. NTT compatibility conditions

If an NTT is used for multiplication in \(R_q\), the selected modulus (or each modulus in a future multi-modulus representation) must support a primitive \(2N\)-th root of unity with the required properties. For a prime modulus, a standard sufficient condition is

\[
2N \mid (q-1).
\]

The transform convention, root construction, inverse scaling, and modular arithmetic requirements must be specified and tested. A modulus of the form \(q=2^w-\delta\) is not automatically NTT-compatible.

## 5. Relationship to AsymRed

The current AsymRed scalar routine supports only

\[
q_A=2^w-\delta,\qquad w\in\{54,55\},
\]

with

\[
1\le\delta\le 2^{\lfloor w/2\rfloor}-1
\]

and input bound

\[
0\le z\le(q_A-1)^2.
\]

AsymRed remains a separately verified scalar arithmetic component. It is not yet established that the final BFV ciphertext modulus, or any modulus used by a transform, can or should be represented by one AsymRed modulus. If the design uses several smaller moduli, their suitability must be established individually, including NTT compatibility and the AsymRed input bound at every call site.

## 6. BFV construction details — open decisions

The following details are not yet fixed:

- exact BFV variant and parameterization;
- exact ring degree \(N\);
- modulus architecture: one modulus or a rigorously specified multi-modulus/RNS basis;
- exact modulus values and NTT compatibility, if NTT is selected;
- secret-key and error distributions and their parameters;
- plaintext modulus and encoding of integer data;
- ciphertext and evaluation-key representations;
- decryption correctness condition and noise budget;
- multiplication, relinearization, key switching, and any decision about bootstrapping;
- security assumption and a defensible security estimate using a recognized methodology.

A simplified LWE relation such as \(\mathbf c=\mathbf a\mathbf s+\mathbf e\pmod q\) is not, by itself, a complete BFV encryption scheme or FHE construction.

## 7. Decisions required before implementation

The next design review must settle, in order:

1. Exact ring degree \(N\), with rationale.
2. Plaintext modulus and intended integer message range.
3. Exact ciphertext-modulus architecture and values.
4. NTT/transform requirements and compatibility, if NTT is selected.
5. Secret, error, ciphertext, and evaluation-key distributions/representations.
6. Correctness/noise analysis and a security estimate.
7. The precise interface and proven operand bounds for any AsymRed call sites.

Until these decisions are resolved, the repository should describe AsymRed as a verified scalar arithmetic component under its stated bounds, not as an integrated BFV subsystem.

## 8. Scope guardrails

- Preserve the doctoral Paper 1 title and lattice-based FHE direction.
- Primary scheme: BFV; BGV is only a possible later comparison.
- Keep the implementation target to software on general-purpose processors.
- Do not add FPGA, ASIC, or dedicated-hardware work.
- Keep this project separate from the complementary RNS-BFV paper.
- Do not claim end-to-end FHE functionality, security, constant-time execution, or performance before the corresponding construction and evidence exist.
