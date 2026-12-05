# Doctoral FHE parameter specification — working draft

## Purpose and status

This document consolidates the parameter choices previously discussed for the doctoral Paper 1 project. It is a design baseline, not a finalized cryptographic parameter set. Items explicitly marked **open** must be resolved before implementation claims or security estimates are made.

The project scope remains software on general-purpose processors. This is the doctoral Paper 1 project, not the separate complementary RNS-BFV publication.

## 1. Polynomial ring baseline

The previously discussed ring is the negacyclic polynomial ring

[
R_q = \mathbb{Z}_q[X]/(X^N+1).
]

The polynomial degree (N) is intended to be a power of two. This choice supports negacyclic polynomial multiplication and can permit an NTT implementation when the modulus and transform roots satisfy the required algebraic conditions.

**Status:** baseline retained from earlier project documentation; exact (N) is not yet selected.

## 2. Previously discussed reference points

The earlier project README included these illustrative points:

| Polynomial degree | Approximate modulus bit length | Status |
|---:|---:|---|
| (N=4096) | (log_2 q\approx109) | Reference point only |
| (N=8192) | (log_2 q\approx218) | Reference point only |

These values are not exact moduli, do not specify prime factors or an RNS basis, and do not by themselves establish a security level. They must not be treated as a finalized parameter selection.

## 3. NTT compatibility conditions

If an NTT is used for multiplication in (R_q), the chosen modulus (or each modulus in a future multi-modulus representation) must support a primitive (2N)-th root of unity with the required properties. For a prime modulus, a standard sufficient condition is

[
2N \mid (q-1).
]

The exact transform convention, root construction, inverse scaling, and modular arithmetic requirements must be specified and tested.

The fact that a modulus has the form (q=2^w-\delta) does **not** by itself imply NTT compatibility.

## 4. Relationship to AsymRed

The current AsymRed scalar routine supports only

[
q_A=2^w-\delta,\qquad w\in\{54,55\},
]

with

[
1\le\delta\le 2^{\lfloor w/2\rfloor}-1
]

and input bound

[
0\le z\le(q_A-1)^2.
]

This is a separate, precisely bounded arithmetic component. It is not yet established that the final FHE modulus (q), or any modulus used by an NTT, can or should be represented by one AsymRed modulus. If the eventual design uses several smaller moduli, their suitability must be established individually, including NTT compatibility and the AsymRed input bound at every call site.

Do not infer a multi-modulus/RNS design from the approximate 109-bit or 218-bit reference points. Do not import parameters from the separate complementary RNS-BFV paper.

## 5. Cryptographic construction — open decisions

The repository and recovered prior decisions do not yet establish:

- the FHE scheme family (BFV, BGV, CKKS, or another construction);
- whether the design is exact-integer or approximate-arithmetic FHE;
- the secret-key and ciphertext representations;
- error/noise distributions and their parameters;
- the decryption correctness condition and noise budget;
- multiplication, relinearization, key switching, or bootstrapping strategy;
- the security assumption and a defensible security estimate.

These decisions must be made coherently. In particular, a simplified LWE relation such as (\mathbf c=\mathbf a\mathbf s+\mathbf e\pmod q) is not, on its own, a complete encryption scheme or FHE construction.

## 6. Decisions required before implementation

The next design review must settle, in order:

1. Exact ring degree (N), with rationale.
2. Exact modulus architecture: one prime modulus or a defined multi-modulus/RNS basis.
3. Exact modulus values and proof of NTT compatibility, if NTT is selected.
4. FHE scheme family and arithmetic semantics.
5. Secret, error, ciphertext, and evaluation-key distributions/representations.
6. Correctness/noise analysis and a security estimate using a recognized methodology.
7. The precise interface and proven operand bounds for any AsymRed call sites.

Until these decisions are resolved, the repository should describe AsymRed as a verified scalar arithmetic component under its stated bounds, not as an integrated FHE subsystem.

## 7. Scope guardrails

- Preserve the doctoral title and the lattice-based FHE research direction.
- Keep the implementation target to software on general-purpose processors.
- Do not add FPGA, ASIC, or dedicated-hardware work.
- Keep this project separate from the complementary RNS-BFV paper.
- Do not claim end-to-end FHE functionality, security, constant-time execution, or performance before the corresponding construction and evidence exist.
