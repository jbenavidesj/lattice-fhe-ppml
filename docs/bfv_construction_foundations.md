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
R_Q=R/QR,\qquad
R_t=R/tR.
\]

Here:

- \(Q\) is the ciphertext coefficient modulus.
- \(t\) is the plaintext coefficient modulus.
- \(N\) is the polynomial ring degree.

The values and architecture of \(Q\), \(t\), and \(N\) remain open. In particular, this document does not select a single-modulus or multi-modulus/RNS ciphertext representation.

All polynomial products use the negacyclic relation \(X^N=-1\).

## 3. Plaintext embedding and scaling

A plaintext is an element

\[
m\in R_t.
\]

For coefficientwise signed interpretation, each plaintext coefficient modulo \(t\) is represented by its unique centered integer lift in
\[
\mathcal I_t=
\left[-\left\lfloor\frac t2\right\rfloor,
\left\lceil\frac t2\right\rceil-1\right].
\]
For even \(t\), the midpoint residue is represented by \(-t/2\). This convention is used consistently for plaintext encoding, decoding, and the noise analysis.

For a single ciphertext modulus \(Q\), define the usual BFV scale

\[
\Delta=\left\lfloor\frac Qt\right\rfloor.
\]

The initial plaintext embedding into \(R_Q\) is

\[
\mu=\Delta m\pmod Q,
\]

where the coefficients of \(m\) are interpreted through their selected integer representatives before multiplication by \(\Delta\).

This is a scaled embedding, not a ring homomorphism from all of \(R_t\) into \(R_Q\). Correctness depends on the decryption rounding procedure and a noise bound.

The ratio \(Q/t\), the centered plaintext range, the rounding convention, and the initial encryption-error support are treated explicitly in Section 8. Correctness for homomorphic operations requires the additional operation-specific bounds developed separately.

## 4. Secret and error distributions

The candidate sampling distributions for this Paper 1 construction are specified in
`docs/bfv_encryption_generation_spec.md`. In summary:

- the secret \(s\) and encryption randomness \(u\) have independent,
  coefficientwise uniform ternary samples in \(\{-1,0,1\}\);
- the key-generation error \(e\) and fresh encryption errors \(e_1,e_2\)
  have independent coefficientwise centered-binomial samples
  \(\mathrm{CBD}_{\eta}\);
- the parameter \(\eta\) remains symbolic and is not assigned a concrete
  value in this document.

These are explicit candidate construction assumptions, not a security claim
or a final parameter selection. The sampling specification, support bounds,
independence requirements, and implementation obligations are recorded in
the dedicated generation specification. A production implementation must
use a cryptographically secure randomness source; deterministic test vectors
are for tests only.
## 5. Public-key relation and sign convention

Fix one sign convention and use it consistently. This specification uses

\[
b=-as+e\pmod Q,
\]

where \(a\) is sampled uniformly from \(R_Q\), and \(e\) is a small error polynomial.

The public key is

\[
pk=(b,a),
\]

and the secret key is \(sk=s\).

The relation can be checked algebraically:

\[
b+as=e\pmod Q.
\]

Implementations and tests must not silently switch to the alternative convention \(b=as+e\) without changing the corresponding encryption and decryption formulas.

## 6. Encryption

To encrypt \(m\in R_t\) under the public key, sample \(u\) coefficientwise
from the ternary distribution and sample fresh independent
\(e_1,e_2\sim\mathrm{CBD}_{\eta}\), as specified in
`docs/bfv_encryption_generation_spec.md`.

Using the public-key order \((b,a)\), define

\[
c_0=bu+e_1+\Delta m\pmod Q,
\]

\[
c_1=au+e_2\pmod Q.
\]

The ciphertext is

\[
c=(c_0,c_1)\in R_Q^2.
\]

The distributions and independence requirements are fixed as candidate
sampling assumptions in `docs/bfv_encryption_generation_spec.md`; concrete
parameter selection and production sampling implementation remain open.

## 7. Decryption and correctness equation

For a ciphertext \(c=(c_0,c_1)\), first compute

\[
v=c_0+c_1s\pmod Q.
\]

Substituting the encryption equations gives

\[
\begin{aligned}
v
&=bu+e_1+\Delta m+(au+e_2)s\pmod Q\\
&=\Delta m+eu+e_1+e_2s\pmod Q.
\end{aligned}
\]

Thus the pre-decryption error polynomial is

\[
e_{\mathrm{enc}}=eu+e_1+e_2s.
\]

Let \(\widetilde v\) be the coefficientwise centered integer lift of the residue polynomial \(v\), using the fixed centered-lift convention. The conceptual BFV decoding operation is coefficientwise scaling and nearest-integer rounding:

\[
\operatorname{Dec}(c)
=
\left\lfloor
\frac{t}{Q}\widetilde v
\right\rceil
\pmod t.
\]

The rounding convention used by the Paper 1 scale-and-round analysis is nearest-integer rounding with ties toward \(+\infty\). The implementation, tests, and proofs must use this same convention.

The correctness obligation is to prove that, for every coefficient and every supported message/circuit, this operation recovers the intended plaintext residue. The expression for \(e_{\mathrm{enc}}\) is only the initial encryption-noise expression; it is not the complete noise analysis for homomorphic additions and multiplications.

A correct implementation must not assume that the algebraic cancellation above alone proves successful decryption.

## 8. Decryption-correctness obligation

For the initial two-component encryption construction, write the decryption
phase as
\[
v=\Delta m+e_{\mathrm{enc}}\pmod Q,
\qquad
\|e_{\mathrm{enc}}\|_\infty\le E_{\mathrm{enc}},
\]
where the plaintext coefficients use the centered interval
\[
\mathcal I_t=
[-\lfloor t/2\rfloor,\lceil t/2\rceil-1]
\]
and hence
\[
\|m\|_\infty\le M,\qquad M=\lfloor t/2\rfloor
\]
when the full interval is supported.

Let \(\widetilde v\) be the coefficientwise centered integer lift of
the phase residue. There exists an integer polynomial \(\kappa\) such that
\[
\widetilde v=\Delta m+e_{\mathrm{enc}}-Q\kappa.
\]
Using \(Q=t\Delta+r\), where \(r=Q\bmod t\), gives
\[
\frac{t}{Q}\widetilde v
=
m-t\kappa+
\frac{t e_{\mathrm{enc}}-r m}{Q}.
\]
The integer term \(-t\kappa\) vanishes after reduction modulo \(t\).
Furthermore, coefficientwise,
\[
\left\|
\frac{t e_{\mathrm{enc}}-r m}{Q}
\right\|_\infty
\le
\frac{tE_{\mathrm{enc}}+rM}{Q}.
\]
Therefore, the following strict inequality is sufficient for initial
coefficientwise decryption correctness:
\[
\boxed{tE_{\mathrm{enc}}+rM<Q/2.}
\]
It places every scaled coefficient strictly within one half of its
intended integer, so nearest-integer rounding recovers
\(m-t\kappa\). The strict inequality avoids dependence on the tie rule,
although the implementation and all other analyses must retain the
specified convention of ties toward \(+\infty\).

For the candidate supports in
`docs/bfv_encryption_generation_spec.md`,
\[
E_{\mathrm{enc}}\le(2N+1)\eta.
\]
Thus, when the full centered plaintext interval is supported, a
candidate-specific sufficient condition is
\[
\boxed{
t(2N+1)\eta+r\lfloor t/2\rfloor<Q/2.
}
\]
This is a deterministic sufficient condition, not a security estimate
or a claim that any particular parameter set satisfies it.

The initial phase-lift quotient is explicitly accounted for above:
its contribution is an integer multiple of \(t\) after scaling and
therefore disappears modulo \(t\). This does not remove the separate
phase-lift and component-reconstruction obligations that arise in
homomorphic multiplication or other operations.

Plaintext no-wrap and ciphertext decryption correctness remain distinct
obligations:

- Plaintext no-wrap ensures that arithmetic in \(R_t\) represents the
  intended integer computation without unintended modular wrap-around.
- BFV decryption correctness ensures that the ciphertext decrypts to the
  intended element of \(R_t\).

The initial inequality above addresses the latter for the stated
encryption construction. Each supported homomorphic operation and
circuit still requires its own complete error recurrence, lift bounds,
and strict final decryption-margin verification. Both plaintext no-wrap
and ciphertext decryption correctness are required for an exact-integer
FHE claim.

## 9. Homomorphic addition

Given two ciphertexts of the same supported form,

\[
c=(c_0,c_1),\qquad c'=(c'_0,c'_1),
\]

their componentwise sum is

\[
c_{+}=(c_0+c'_0,\ c_1+c'_1)\pmod Q.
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

with products and sums in \(R_Q\).

Its decryption expression before BFV scale management is

\[
d_0+d_1s+d_2s^2
=(c_0+c_1s)(c'_0+c'_1s).
\]

This identity explains why the tensor product represents the product of the two underlying decryption expressions. It does not yet give a correctly scaled BFV ciphertext of the desired plaintext product.

A complete BFV multiplication must manage the scale introduced by the two input embeddings. It therefore requires the precise variant-specific scale-and-round operation on the tensor components, together with a proof that the resulting decryption expression corresponds to the product in \(R_t\) within the permitted error.

For the Paper 1 multiplication recurrence, scale-and-round is defined componentwise by
\[
\widehat d_j=\operatorname{round}\left(\frac{t}{Q}d_j\right),
\]
using nearest-integer rounding with ties toward \(+\infty\). The resulting rounding contribution is bounded in `docs/doctoral_paper1_bfv_noise_recurrence.md`, Section 6. This fixes the arithmetic convention; it does not by itself establish end-to-end multiplication correctness or validate concrete parameters. No ad hoc alternative coefficientwise division is permitted.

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

1. Review and freeze the symbolic candidate BFV variant, including the public-key sign convention, plaintext embedding, centered representatives, and decryption rounding; keep unresolved parameter and modulus-architecture choices explicit.
2. Complete and verify the initial encryption/decryption correctness
   inequality for the selected centered-lift convention, including the
   initial phase-lift quotient and floor-scale discrepancy, and establish
   the plaintext no-wrap condition for the intended input domain.
3. Review the specified candidate distributions and validate the production sampling requirements, including secure randomness, unbiased sampling, independence, and domain separation.
4. Review and validate the existing addition/subtraction and multiplication noise recurrences, including plaintext quotient and ciphertext phase-lift contributions.
5. Validate the integration of componentwise scale-and-round into the multiplication correctness proof, including its rounding-error contribution.
6. Specify gadget decomposition, evaluation keys, and relinearization.
7. Select \(N,t,Q\) and any modulus architecture from the workload, correctness, NTT, and security constraints.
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
- Keep \(t\), \(Q\), and \(N\) open until justified.
- Do not claim a complete BFV/FHE implementation, exact decryption correctness, security, constant-time behavior, or performance without the corresponding proof and evidence.
