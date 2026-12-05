# BFV construction foundations — working specification

## 1. Purpose and status

This document establishes a mathematically explicit design baseline for the BFV construction that will eventually sit above the project's validated arithmetic modules.

It is a construction specification, not an implementation and not a finalized parameter set. It does not claim a security level, decryption correctness for any concrete parameters, or a complete FHE implementation.

The project remains software-only on general-purpose processors. This specification is for the doctoral Paper 1 and must not import the parameter choices or implementation assumptions of the separate complementary RNS-BFV publication.

## 2. Ring and modulus roles

Let \(N\) be the selected ring degree, which remains open. The intended power-of-two degree is also open pending a security and implementation rationale.

Define

\[
R=\mathbb Z[X]/(X^N+1),\qquad
R_q=R/qR,\qquad
R_t=R/tR.
\]

Here:

- \(q\) is the ciphertext coefficient modulus.
- \(t\) is the plaintext coefficient modulus.
- \(N\) is the polynomial ring degree.

The values and architecture of \(q\), \(t\), and \(N\) remain open. In particular, this document does not select a single-modulus or multi-modulus/RNS ciphertext representation.

All polynomial products use the negacyclic relation \(X^N=-1\).

## 3. Plaintext embedding and scaling

A plaintext is an element

\[
m\in R_t.
\]

For coefficientwise signed interpretation, a residue modulo \(t\) is represented by its centered integer lift. The exact centered interval convention must be fixed consistently in the encoding and decoding implementation.

For a single ciphertext modulus \(q\), define the usual BFV scale

\[
\Delta=\left\lfloor\frac qt\right\rfloor.
\]

The initial plaintext embedding into \(R_q\) is

\[
\mu=\Delta m\pmod q,
\]

where the coefficients of \(m\) are interpreted through their selected integer representatives before multiplication by \(\Delta\).

This is a scaled embedding, not a ring homomorphism from all of \(R_t\) into \(R_q\). Correctness depends on the decryption rounding procedure and a noise bound.

The ratio \(q/t\), the rounding convention, and all coefficient bounds must be treated explicitly in a future correctness proof.

## 4. Secret and error distributions

Key generation requires a secret polynomial \(s\in R\) and error polynomials sampled from specified distributions over small integer coefficients.

The following choices remain open and must be justified before implementation:

- secret distribution and coefficient support;
- error distribution, parameter, and sampling method;
- whether the secret is ternary or drawn from another small distribution;
- whether errors are independent across key generation and encryption;
- exact rejection, sampling, and serialization rules.

For the algebraic description below, write \(s\) for the secret polynomial and \(e,e_1,e_2\) for error polynomials. No distributional or security claim follows until those distributions are fixed.

Uniform ring elements used as public randomness must be sampled uniformly from the selected finite ring representation. A production implementation must use a cryptographically secure randomness source; deterministic test vectors are for tests only.

## 5. Public-key relation and sign convention

Fix one sign convention and use it consistently. This specification uses

\[
b=-as+e\pmod q,
\]

where \(a\) is sampled uniformly from \(R_q\), and \(e\) is a small error polynomial.

The public key is

\[
pk=(b,a),
\]

and the secret key is \(sk=s\).

The relation can be checked algebraically:

\[
b+as=e\pmod q.
\]

Implementations and tests must not silently switch to the alternative convention \(b=as+e\) without changing the corresponding encryption and decryption formulas.

## 6. Encryption

To encrypt \(m\in R_t\) under the public key, sample a small/randomness polynomial \(u\) according to a distribution that remains to be specified, together with fresh error polynomials \(e_1,e_2\).

Using the public-key order \((b,a)\), define

\[
c_0=bu+e_1+\Delta m\pmod q,
\]

\[
c_1=au+e_2\pmod q.
\]

The ciphertext is

\[
c=(c_0,c_1)\in R_q^2.
\]

The exact distributions for \(u,e_1,e_2\), their independence requirements, and any implementation-specific sampling optimizations remain open. They must be chosen as part of a complete BFV variant, not inferred from these equations.

## 7. Decryption and correctness equation

For a ciphertext \(c=(c_0,c_1)\), first compute

\[
v=c_0+c_1s\pmod q.
\]

Substituting the encryption equations gives

\[
\begin{aligned}
v
&=bu+e_1+\Delta m+(au+e_2)s\pmod q\\
&=\Delta m+eu+e_1+e_2s\pmod q.
\end{aligned}
\]

Thus the pre-decryption error polynomial is

\[
\eta=eu+e_1+e_2s.
\]

Let \(\widetilde v\) be the coefficientwise centered integer lift of the residue polynomial \(v\), using the fixed centered-lift convention. The conceptual BFV decoding operation is coefficientwise scaling and nearest-integer rounding:

\[
\operatorname{Dec}(c)
=
\left\lfloor
\frac{t}{q}\widetilde v
\right\rceil
\pmod t.
\]

The exact tie-breaking rule for rounding must be defined in code and used identically in tests and proofs.

The correctness obligation is to prove that, for every coefficient and every supported message/circuit, this operation recovers the intended plaintext residue. The expression for \(\eta\) is only the initial encryption-noise expression; it is not the complete noise analysis for homomorphic additions and multiplications.

A correct implementation must not assume that the algebraic cancellation above alone proves successful decryption.

## 8. Decryption-correctness obligation

A future proof must account for all of the following:

1. The centered representative of each plaintext coefficient.
2. The discrepancy between \(\Delta=\lfloor q/t\rfloor\) and the exact rational scale \(q/t\).
3. The centered lift of the ciphertext residue modulo \(q\).
4. The coefficientwise magnitude of the error polynomial \(\eta\).
5. The chosen nearest-integer rounding and tie convention.
6. The effect of every supported homomorphic operation on the decryption expression.
7. The plaintext no-wrap condition for interpreting residues as ordinary signed integers.

The familiar informal statement that the noise must be “less than half the scale” is not sufficient as a paper proof unless the scale-rounding discrepancy and centered message range are also included.

The exact sufficient inequality must be derived for the selected centered interval, embedding, and rounding convention. No numerical noise threshold is asserted in this document.

Plaintext no-wrap and ciphertext decryption correctness are distinct obligations:

- Plaintext no-wrap ensures that arithmetic in \(R_t\) represents the intended integer computation.
- BFV decryption correctness ensures that the ciphertext decrypts to the intended element of \(R_t\).

Both are required for an exact-integer FHE claim.

## 9. Homomorphic addition

Given two ciphertexts of the same supported form,

\[
c=(c_0,c_1),\qquad c'=(c'_0,c'_1),
\]

their componentwise sum is

\[
c_{+}=(c_0+c'_0,\ c_1+c'_1)\pmod q.
\]

The decryption expression is the sum of the two original decryption expressions. The resulting plaintext is the sum in \(R_t\), provided the BFV decoding correctness bound remains satisfied.

Subtraction is defined componentwise in the same way with modular subtraction. The implementation must preserve canonical coefficient representatives and reject incompatible ring contexts.

The noise bound for an addition node must be propagated from the two input ciphertext bounds; it must not be assumed constant.

## 10. Homomorphic multiplication: conceptual tensor product

For two size-two ciphertexts

\[
c=(c_0,c_1),\qquad c'=(c'_0,c'_1),
\]

the unrelinearized tensor product has three components:

\[
d_0=c_0c'_0,
\]

\[
d_1=c_0c'_1+c_1c'_0,
\]

\[
d_2=c_1c'_1,
\]

with products and sums in \(R_q\).

Its decryption expression before BFV scale management is

\[
d_0+d_1s+d_2s^2
=(c_0+c_1s)(c'_0+c'_1s).
\]

This identity explains why the tensor product represents the product of the two underlying decryption expressions. It does not yet give a correctly scaled BFV ciphertext of the desired plaintext product.

A complete BFV multiplication must manage the scale introduced by the two input embeddings. It therefore requires the precise variant-specific scale-and-round operation on the tensor components, together with a proof that the resulting decryption expression corresponds to the product in \(R_t\) within the permitted error.

The exact scale-and-round formula, rounding convention, and its effect on the noise bound remain open in this specification. They must be derived from a named and internally consistent BFV variant before implementation. No ad hoc coefficientwise division is permitted.

## 11. Relinearization and evaluation keys

The tensor product has three components and decrypts using \(1,s,s^2\). To return to a size-two ciphertext, a relinearization procedure must replace the \(s^2\) contribution by an equivalent expression under the original secret key.

A standard conceptual approach is to publish an evaluation key that encrypts gadget-scaled information about \(s^2\) under \(s\). The evaluator decomposes the third ciphertext component into gadget digits and combines them with the evaluation-key entries.

The following must be specified before implementation:

- gadget base and decomposition length;
- exact evaluation-key message and encryption convention;
- evaluation-key error distribution;
- digit decomposition for signed/canonical residues;
- key-switching equation and resulting ciphertext component order;
- noise added by key switching;
- security treatment of evaluation-key material.

Relinearization is not merely truncating the third component. Dropping \(d_2\) would generally change the decryption result and is invalid.

## 12. Noise accounting plan

The implementation and paper must track a mathematically defined bound for the decryption error at every circuit node.

At minimum, the analysis must distinguish:

- initial encryption error;
- addition/subtraction noise growth;
- tensor-product noise and scale-management error;
- relinearization/key-switching error;
- any error introduced by modulus switching or other future operations.

A single scalar “noise budget” is acceptable only if its relation to coefficientwise polynomial bounds and the decryption-correctness inequality is explicitly derived.

The first implementation should expose diagnostic/reference noise calculations only after the corresponding mathematical formulas are established. It must not report a heuristic number as a proof of correctness.

## 13. Security obligations

The algebraic equations in this document do not establish security.

A security analysis must identify the exact decisional/search problem and ring/module setting induced by the final construction, account for the chosen secret and error distributions, and estimate security using a recognized methodology and documented assumptions.

The final report must state:

- the security model and attack classes considered;
- ring dimension and modulus architecture;
- secret and error distributions;
- estimator version and inputs;
- classical and, where appropriate, quantum estimates;
- limitations and assumptions of the estimate.

No security level is claimed at this stage.

## 14. Implementation sequence and gates

The implementation should proceed only after each mathematical gate is reviewed:

1. Freeze the exact BFV variant, public-key sign convention, embedding, and decryption rounding.
2. Derive the initial encryption correctness inequality for the selected centered-lift convention.
3. Specify distributions and their sampling requirements.
4. Derive addition and multiplication noise recurrences.
5. Specify scale management for multiplication.
6. Specify gadget decomposition, evaluation keys, and relinearization.
7. Select \(N,t,q\) and any modulus architecture from the workload, correctness, NTT, and security constraints.
8. Implement deterministic reference equations and independent test vectors.
9. Add cryptographically secure sampling and production interfaces.
10. Validate the actual Cargo crate and later perform end-to-end encryption/decryption and homomorphic tests.

No encryption, decryption, key generation, multiplication, or relinearization code should be added merely from the conceptual equations before the variant-specific correctness and parameter obligations are settled.

## 15. Scope guardrails

- BFV is the primary scheme direction.
- BGV remains a possible later comparison only; CKKS is outside the initial scope.
- The target is software on general-purpose processors.
- Do not introduce FPGA, ASIC, or dedicated-hardware work.
- Do not import parameters from the complementary RNS-BFV paper.
- Keep \(t\), \(q\), and \(N\) open until justified.
- Do not claim a complete BFV/FHE implementation, exact decryption correctness, security, constant-time behavior, or performance without the corresponding proof and evidence.
