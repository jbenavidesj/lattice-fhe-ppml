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

## 6. Original BFV multiplication convention

The multiplication convention used for the baseline is the original BFV tensor-product procedure: form the tensor components over the integer polynomial ring, **without reducing the tensor products modulo \(Q\)**, then scale each component by \(t/Q\), round coefficientwise, and finally reduce the scaled components modulo \(Q\).

For size-two ciphertexts \(c=(c_0,c_1)\) and \(c'=(c'_0,c'_1)\), use fixed centered integer representatives for the input ciphertext coefficients and define in \(\mathbb Z[X]/(X^N+1)\):
\[
d_0=c_0c'_0,\quad
d_1=c_0c'_1+c_1c'_0,\quad
d_2=c_1c'_1.
\]
No modular reduction by \(Q\) is performed in these three products. Then
\[
\widehat d_j=\left\lfloor\frac{t}{Q}d_j\right\rceil,\quad j=0,1,2,
\]
coefficientwise, with a fixed tie rule. The output tensor ciphertext is
\[
([\widehat d_0]_Q,[\widehat d_1]_Q,[\widehat d_2]_Q).
\]

This distinction is essential. Reducing \(d_j\) modulo \(Q\) before scaling is not an equivalent operation. An exact RNS implementation must therefore support the unreduced tensor products and the subsequent scale-and-round operation, for example through a rigorously sufficient extended basis or exact multiprecision reference path.

For an RNS realization, distinguish the ciphertext modulus (Q) from an auxiliary extension modulus (P). The standard extended-basis route lifts the input ciphertexts from basis (Q) to basis (QP), forms the tensor product modulo (QP), scales down by (t/Q) into basis (P), and then switches the result back to basis (Q). The exact-integer oracle above defines the intended result independently of that implementation.

A simple sufficient worst-case condition for the (QP) tensor representation to preserve the centered integer tensor coefficients is (P>NQ), assuming every input ciphertext coefficient is represented in the centered interval of magnitude at most (Q/2). Indeed, each coefficient of (d_0) or (d_2) is bounded by (NQ^2/4), while each coefficient of (d_1), a sum of two negacyclic products, is bounded by (NQ^2/2). Thus (QP>NQ^2) prevents wraparound of every tensor coefficient in the extended modulus. This is a conservative sufficient bound, not a selected parameter or a claim that this (P) is optimal. If the implementation uses a different lifting or correction procedure, it must prove an equivalent bound for that procedure.

The auxiliary modulus (P) is not the BFV ciphertext modulus (Q), not the plaintext modulus (t), and not a new security parameter chosen independently: it is an implementation extension used to realize the exact scale-and-round operation. Its factorization into auxiliary RNS limbs and its NTT properties remain open.

This is the standard BFV multiplication structure described by Kim, Polyakov, and Zucca: tensor products are formed without modular reduction and then scaled by \(t/Q\). Their analysis also discusses RNS modulus extension for implementing this step. See [Revisiting Homomorphic Encryption Schemes for Finite Fields](https://opencryptology.org/2021/204/versions/20210510T194705Z.pdf), Section 2.2.2 and the discussion of BFV multiplication.

## 7. Exact multiplication identity and quotient polynomials

For each input ciphertext, use the exact integer-lift relation
\[
c_0+c_1s=\Delta m+e+QI,\qquad
c'_0+c'_1s=\Delta m'+e'+QI',
\]
where \(I,I'\in R\) are integer quotient polynomials determined by the chosen centered input component representatives and the secret polynomial. They are not assumed to be zero.

Define the component rounding errors by
\[
\widehat d_j=\frac{t}{Q}d_j+\rho_j,\qquad
\|\rho_j\|_\infty\le\frac12.
\]
Before the final reduction modulo \(Q\), the tensor ciphertext decryption phase is exactly
\[
\widehat d_0+\widehat d_1s+\widehat d_2s^2
=\frac{t}{Q}(c_0+c_1s)(c'_0+c'_1s)
+\rho_0+\rho_1s+\rho_2s^2.
\]

Expanding the two input relations gives
\[
\begin{aligned}
\frac{t}{Q}(c_0+c_1s)(c'_0+c'_1s)
={}&\frac{t\Delta^2}{Q}mm'
+\frac{t\Delta}{Q}(me'+m'e)
+\frac{t}{Q}ee'\\
&+t\Delta(mI'+Im')
+t(eI'+Ie')
+tQII'.
\end{aligned}
\]
Since \(Q=t\Delta+r\),
\[
\frac{t\Delta^2}{Q}=\Delta-\frac{\Delta r}{Q},
\qquad t\Delta=Q-r.
\]
After reducing the phase modulo \(Q\), the \(tQII'\) term vanishes and
\[
t\Delta(mI'+Im')\equiv-r(mI'+Im')\pmod Q.
\]

Therefore, if the plaintext product has no coefficient wrap modulo \(t\), the complete multiplication error relative to \(\Delta mm'\) is
\[
\boxed{
\begin{aligned}
e_{\mathrm{mul}}={}&-\frac{\Delta r}{Q}mm'
+\frac{t\Delta}{Q}(me'+m'e)
+\frac{t}{Q}ee'\\
&-r(mI'+Im')
+t(eI'+Ie')
+\rho_0+\rho_1s+\rho_2s^2
\pmod Q.
\end{aligned}}
\]
The equality is a congruence modulo \(Q\); the displayed rational terms combine with the rounding terms to give the corresponding integer phase residue.

If the centered plaintext product is \(m_{\mathrm{out}}\) and
\[
mm'=m_{\mathrm{out}}+th,
\]
then the error relative to \(\Delta m_{\mathrm{out}}\) has the additional term \(-rh\). The initial model and test profile use no plaintext wrap, so \(h=0\).

The quotient terms \(I,I'\) are essential. They arise because the integer evaluation \(c_0+c_1s\) need not equal the small centered decryption phase as an integer polynomial; it equals that phase plus \(Q\) times a quotient. Omitting them gives an incomplete multiplication-noise analysis.

## 8. Deterministic coefficientwise bound

Let
\[
M=\|m\|_\infty,\quad M'=\|m'\|_\infty,\quad
E=\|e\|_\infty,\quad E'=\|e'\|_\infty,
\]
\[
J=\|I\|_\infty,\qquad J'=\|I'\|_\infty,
\]
and \(H=\|h\|_\infty\). For negacyclic multiplication, use the conservative bound
\[
\|ab\|_\infty\le N\|a\|_\infty\|b\|_\infty.
\]
Also,
\[
E_{\mathrm{round}}\le\frac12(1+\|s\|_1+\|s^2\|_1).
\]
A deterministic sufficient bound for the complete product error is therefore
\[
\boxed{
\begin{aligned}
E_{\mathrm{mul}}\le{}&
\frac{\Delta r}{Q}NMM'
+\frac{t\Delta}{Q}N(ME'+M'E)
+\frac{t}{Q}NEE'\\
&+rN(MJ'+M'J)
+tN(EJ'+E'J)
+E_{\mathrm{round}}+rH.
\end{aligned}}
\]
This is a worst-case bound and may be loose. Tighter bounds require a separately justified ring norm or probabilistic analysis; they must not be silently substituted for the deterministic inequality.

For centered input ciphertext components with coefficient magnitude at most \(Q/2\), a simple deterministic quotient bound follows from
\[
I=\frac{c_0+c_1s-\Delta m-e}{Q}:
\qquad
J\le\frac12+\frac{N}{2}\|s\|_\infty
+\frac{\Delta M+E}{Q},
\]
and analogously for \(J'\). A tighter bound may be obtained from the actual ciphertext representation or a proven distributional argument. In particular, the quotient must not be assumed zero or treated as independent of the ciphertext without justification.

The final correctness gate remains
\[
tE_{\mathrm{mul}}+rM_{\mathrm{out}}<Q/2,
\]
with the exact centered plaintext output bound \(M_{\mathrm{out}}\) and the selected decoding convention. If the conservative bound fails, that does not prove the ciphertext is incorrect; it means this deterministic estimate is insufficient and must be tightened or the candidate rejected.

## 9. Relinearization and deferred relinearization

The tensor product has three components and its pre-relinearization phase is
\[
d_0+d_1s+d_2s^2
\]
before scale-and-round, with the scale-and-round operation defined in Section 6.

Relinearization must replace the \(s^2\) contribution using a specified evaluation key and gadget decomposition. Its key-switching error must be derived from the actual evaluation-key equations, digit bounds, and error distribution, and then added to the complete multiplication error. No numerical or symbolic key-switching bound is asserted until those choices are fixed.

For deferred relinearization, retain every component and its associated secret power. Deferral is permitted only while the full phase identity, all component bounds, and the exact scale state are preserved. It does not permit dropping components or treating a larger ciphertext as size two. Any deferred schedule must be compared with immediate relinearization under identical parameters and circuit operations.

## 10. RNS implementation and validation requirements

The RNS implementation must reproduce the integer-ring tensor products before scaling. Reducing each tensor component modulo \(Q\) before scale-and-round is explicitly rejected: it changes the result and can cause decryption failure.

The reference implementation must:
1. use arbitrary-precision integers for the input lifts and unreduced tensor products;
2. calculate \(I,I'\) exactly from the input ciphertext components and the secret in the test harness;
3. apply the fixed coefficientwise rounding rule to \(td_j/Q\);
4. reduce the scaled components modulo \(Q\) only after rounding;
5. compare the output phase and decoded plaintext against the derived quotient-aware identity;
6. test nonconstant negacyclic polynomials, negative coefficients, quotient polynomials different from zero, and nonzero \(r\).

Only after this reference is stable should an RNS extended-basis implementation be introduced. Approximate base conversion remains excluded until its error is separately quantified and incorporated into the correctness analysis.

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
