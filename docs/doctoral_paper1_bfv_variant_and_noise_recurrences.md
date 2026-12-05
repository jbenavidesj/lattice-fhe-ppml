# Doctoral Paper 1 — BFV variant and symbolic noise recurrences

## Identity and scope

This note belongs exclusively to the doctoral thesis Paper 1:

**An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures**

It does not belong to the separate complementary publication and imports no parameters or experimental results from it. The implementation target is software on general-purpose processors only.

This note formalizes a coherent baseline variant and derives symbolic bounds. It deliberately leaves numerical parameters and the final security assessment open.

## 1. Baseline variant fixed for mathematical development

Use the standard coefficient-embedding BFV construction over
[
R=mathbb Z[X]/(X^N+1),quad R_Q=R/QR,quad R_t=R/tR,
]
with a power-of-two (N), plaintext modulus (t), and ciphertext modulus (Q>t).

The conceptual scheme is single-modulus BFV with
[
Delta=lfloor Q/tfloor,quad r=Q-tDelta,quad 0le r<t.
]
The RNS limbs are only an exact representation of arithmetic modulo (Q); they must implement the same ring operations and scale-and-round semantics as the conceptual (R_Q) scheme. An approximate RNS base conversion is not part of this baseline.

Fix the public-key sign convention
[
b=-as+e_{pk}pmod Q,
]
and ciphertext decryption phase
[
v=c_0+c_1spmod Q.
]
Encryption and evaluation-key sampling distributions remain open. The algebraic sign convention is fixed; distributions must be separately justified for security.

The plaintext centered interval is
[
I_t=[-lfloor t/2floor, lceil t/2ceil-1]capmathbb Z.
]
All coefficientwise norms below refer to integer lifts under this convention.

## 2. Norm conventions

For (a(X)=sum_{i=0}^{N-1}a_iX^i), define
[
|a|_infty=max_i|a_i|,qquad
|a|_1=sum_i|a_i|.
]
For negacyclic multiplication in (R), the following conservative inequalities hold:
[
|ab|_inftyle N|a|_infty|b|_infty,
]
[
|ab|_1le|a|_1|b|_1.
]
The first follows because each output coefficient is a signed sum of at most (N) products. The second follows by the triangle inequality after folding terms modulo (X^N+1).

For a product of (k) polynomials,
[
left|prod_{j=1}^{k}a_jight|_infty
le N^{k-1}prod_{j=1}^{k}|a_j|_infty.
]
These are bounds on chosen integer lifts before modular reduction. Every use in a correctness proof must establish that the relevant lift is the one represented by the modular computation.

## 3. Ciphertext invariant

For every size-two ciphertext (c=(c_0,c_1)), require a decryption relation
[
c_0+c_1s=Delta m+epmod Q,
]
where (min R_t) is represented coefficientwise in (I_t), and (ein R) is a complete error polynomial under a specified lift.

Define
[
M=|m|_infty,qquad E=|e|_infty.
]
This invariant, rather than a heuristic scalar noise score, is the basis for the recurrences below.

For the decoder (lfloor (t/Q)widetilde vceilmod t), the sufficient coefficientwise correctness condition is
[
tE+rM<Q/2.
]
For all centered plaintexts, one may substitute (Mlelfloor t/2floor). For a circuit-specific no-wrap computation, use its tighter proven (M).

## 4. Initial encryption noise

With the fixed public-key relation (b=-as+e_{pk}), the standard two-component encryption form
[
c_0=bu+e_0+Delta m,qquad c_1=au+e_1pmod Q
]
gives
[
c_0+c_1s=Delta m+e_{pk}u+e_0+e_1spmod Q.
]
Thus
[
e_{enc}=e_{pk}u+e_0+e_1s.
]
A coefficientwise bound is
[
E_{enc}le
N E_{pk}U+E_0+N E_1S,
]
where (E_{pk}=|e_{pk}|_infty), (U=|u|_infty), (E_0=|e_0|_infty), (E_1=|e_1|_infty), and (S=|s|_infty).

This is a deterministic bound conditional on the stated coefficient bounds. If distributions are unbounded (for example, discrete Gaussian), a finite correctness claim must instead specify a tail/failure probability and union-bound it over all coefficients and circuit operations.

## 5. Addition and subtraction recurrences

Let two input ciphertexts satisfy
[
c_0+c_1s=Delta m+e,qquad
c'_0+c'_1s=Delta m'+e'.
]
Componentwise addition gives
[
(c_0+c'_0)+(c_1+c'_1)s
=Delta(m+m')+(e+e')pmod Q.
]
If the intended integer coefficient sum does not wrap modulo (t), then
[
m_+=m+m',quad e_+=e+e',
]
and
[
E_+le E+E'.
]
For subtraction,
[
E_-le E+E'.
]
If plaintext coefficients wrap modulo (t), the centered representative changes by a multiple of (t); because (tDelta=Q-r), an additional deterministic (r)-dependent term appears. Therefore the simple recurrence is only asserted when the declared circuit's plaintext no-wrap condition holds. Modular-wrap circuits require a separate lift analysis.

## 6. Multiplication before scale-and-round

Let
[
v=Delta m+e,qquad v'=Delta m'+e'
]
be integer-lifted decryption phases. The tensor product has three components (d_0,d_1,d_2) with
[
d_0+d_1s+d_2s^2=vv'.
]
Expanding,
[
vv'=Delta^2mm'
+Delta(me'+m'e)+ee'.
]
This identity is exact in the polynomial ring before reduction modulo (Q).

Using (M=|m|_infty), (M'=|m'|_infty), (E=|e|_infty), (E'=|e'|_infty), a conservative bound on the unscaled non-message part is
[
E_{tensor}le
NDelta(ME'+M'E)+NEE'.
]
The product message satisfies
[
|mm'|_inftyle NMM'.
]

This is the tensor-phase bound only. It is not yet the noise of a valid BFV product ciphertext, because the scale must be reduced from approximately (Delta^2) to approximately (Delta).

## 7. Multiplication scale-and-round: unresolved lift issue

The tensor identity in Section 6 is valid before reduction:
[
d_0+d_1s+d_2s^2=(Delta m+e)(Delta m'+e').
]
However, it does **not** by itself justify scaling each tensor component independently and then treating the decryption phase as exactly (t/Q) times the original tensor phase.

The reason is that componentwise scale-and-round acts on chosen integer representatives of (d_0,d_1,d_2). Changing a component lift by a multiple of (Q) changes its scaled value by a multiple of (t), and the weighted sum with powers of (s) must be analyzed under the exact modular decoding convention. The effect cannot be discarded merely because the unscaled components represent the same residues modulo (Q).

Consequently, the post-multiplication noise formula and the bound previously contemplated from a simple sum of three rounding errors are **not established** by this note. No closed (E_{mul}) recurrence is asserted here.

Before adopting a multiplication convention, the project must select one named BFV variant and specify, without ambiguity:
- the tensor component residues and their canonical/centered lifts;
- whether scaling is applied before or after any modulus reduction;
- the exact rounding and tie convention;
- how the resulting component vector is interpreted modulo (Q);
- the induced decryption-phase identity, including all lift/wrap terms;
- a coefficientwise bound for every additional term.

That identity must first be derived on paper and then checked against an arbitrary-precision reference implementation. The RNS implementation must match that reference exactly. Until then, ciphertext-ciphertext multiplication is not ready for implementation and no multiplication noise budget may be claimed.

## 8. Relinearization and deferred relinearization

Before relinearization, a size-three tensor ciphertext has the formal phase
[
d_0+d_1s+d_2s^2.
]
This algebraic identity is valid for the tensor product. It does not establish that a scale-managed BFV product has been correctly formed.

Once a valid multiplication/scale-and-round convention is fixed, relinearization must replace the (s^2) contribution using a specified evaluation key and gadget decomposition. If the resulting size-two ciphertext phase differs from the pre-switch phase by a key-switching error (e_{ks}), then that error must be included in the complete post-switch correctness analysis. No numerical or symbolic (E_{ks}) bound is asserted until the evaluation-key equations, digit bounds, and error distribution are specified.

For deferred relinearization, retain every ciphertext component and its associated secret power. For a size-((k+1)) ciphertext with phase
[
sum_{j=0}^{k}c_js^j,
]
the implementation may defer key switching only while it preserves this full phase identity and proves bounds for all components and intermediate products. At the eventual key switch, include the corresponding key-switching error. Deferral does not permit dropping components or treating a larger ciphertext as size two.

Equivalence tests must compare immediate and deferred paths only after the same fully specified BFV multiplication and key-switching conventions have been implemented. No speedup is implied.

## 9. Circuit recurrence interface

For every circuit node, retain at least
[
(M,E,	ext{ciphertext size},	ext{depth},	ext{lift/no-wrap status}),
]
where (M) is the plaintext coefficient bound and (E) is a proven complete decryption-error bound.

The following transitions are currently justified under the stated no-wrap and lift assumptions:

- Addition/subtraction of size-two ciphertexts:
  [
  M_{out}le M_1+M_2,qquad E_{out}le E_1+E_2.
  ]
- Negacyclic plaintext multiplication:
  [
  M_{out}le NM_1M_2.
  ]
- Plaintext scalar multiplication by integer (a), before modular wrap:
  [
  M_{out}le |a|M,qquad E_{out}le |a|E.
  ]

Ciphertext-ciphertext multiplication is deliberately **not** given a recurrence until Section 7's lift and scale-and-round obligations are resolved. Relinearization is likewise not assigned a noise recurrence until its evaluation-key construction is specified.

For every supported size-two ciphertext node, the final correctness check remains
[
tE_{out}+rM_{out}<Q/2
]
for the exact centered-lift and decoding convention. A circuit is accepted only if every intermediate and final node meets its proven bound.

## 10. RNS equivalence requirement

The RNS implementation must represent the same conceptual modulus (Q) and match an arbitrary-precision single-modulus reference for every operation that has been fully specified.

Currently this includes exact modular addition/subtraction and the already specified polynomial arithmetic. Tensor multiplication as an algebraic operation can be tested independently, but BFV scale-and-round and relinearization must not be declared validated until their lift conventions and equations are fixed.

The CRT oracle is the independent reference. Approximate base conversion is excluded from the correctness path until a separate error proof is incorporated into the decryption analysis.

## 11. Open obligations

Still open and not to be inferred:
- numerical (N,t,Q,q_i);
- secret, error, and ephemeral randomness distributions;
- concrete gadget base, decomposition, and evaluation-key construction;
- security estimate and target;
- exact lift/reduction strategy for componentwise scale-and-round in RNS;
- production rounding/tie behavior;
- tail probability if any distribution is unbounded;
- actual circuit workload beyond the existing provisional scalar test profile.

This note does not establish a complete BFV implementation, RLWE security, constant-time behavior, or performance.

## 12. Next validation task

Implement a pure arbitrary-precision symbolic/reference model for the stated tensor phase and componentwise scale-and-round. Compare it against hand-computed small examples, including positive/negative centered coefficients, boundary rounding, nonconstant negacyclic polynomials, and floor-remainder cases. Do not implement encryption or key switching until the reference semantics and the scale-and-round proof are reviewed.
