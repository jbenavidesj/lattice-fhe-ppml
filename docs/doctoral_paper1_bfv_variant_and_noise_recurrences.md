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

## 7. Componentwise BFV scale-and-round and its error term

For this baseline, define the conceptual scale-and-round map on each tensor component coefficient by coefficient:
[
widehat d_j=leftlfloorrac{t}{Q}widetilde d_jightceilpmod Q,
quad j=0,1,2,
]
where (widetilde d_j) is the declared integer lift and nearest-integer ties are excluded by a strict bound or resolved by a fixed implementation rule.

For each coefficient, write
[
widehat d_j=rac{t}{Q}widetilde d_j+ho_j,
qquad |ho_{j,k}|le	frac12.
]
The post-scale decryption phase is
[
widehat d_0+widehat d_1s+widehat d_2s^2.
]
Its rounding contribution is exactly
[
ho_0+ho_1s+ho_2s^2.
]
A safe coefficientwise bound is
[
E_{round}le	frac12left(1+|s|_1+|s^2|_1ight).
]
The bound is conservative and may be tightened only with a separately proved property of the rounding-error vectors.

The scaled message term is
[
rac{t}{Q}Delta^2mm'
=Delta mm'-rac{Delta r}{Q}mm',
]
because (Q=tDelta+r). Thus the floor remainder produces a deterministic scale discrepancy; it must not be omitted.

Under the no-plaintext-wrap condition for the product, the ideal product message is (mm'). The complete post-multiplication error relative to (Delta mm') is therefore represented by
[
e_{mul}=
rac{t}{Q}left[Delta(me'+m'e)+ee'ight]
-rac{Delta r}{Q}mm'
+ho_0+ho_1s+ho_2s^2,
]
with the understanding that the component rounding is performed on the actual chosen integer lifts and all products are in the negacyclic ring.

A conservative bound follows:
[
E_{mul}le
rac{t}{Q}E_{tensor}
+rac{Delta r}{Q}NMM'
+rac12(1+|s|_1+|s^2|_1).
]
This expression is a symbolic sufficient bound for the stated conceptual componentwise scale-and-round convention. Before implementation, the precise modular representative and component-lift procedure must be fixed and the formula must be checked against an arbitrary-precision reference. It must not be silently substituted for a different library's BFV multiplication convention.

## 8. Relinearization and deferred relinearization

Immediately after tensor multiplication, the ciphertext is size three and its phase is represented by (d_0+d_1s+d_2s^2), or by the scaled components after the scale-and-round operation above.

Relinearization uses an evaluation key to replace the (s^2) contribution. Let the exact key-switching procedure produce a size-two ciphertext whose phase differs from the pre-switch phase by (e_{ks}). Then the post-relinearization error satisfies
[
E_{rel}le E_{mul}+E_{ks}.
]
The value (E_{ks}) must be derived from the evaluation-key error distribution, gadget decomposition, digit bounds, and negacyclic products. It is not assigned a numerical value here.

For deferred relinearization, retain every component and its associated secret power. For a size-((k+1)) ciphertext with phase
[
sum_{j=0}^{k}c_js^j,
]
the implementation may defer key switching only while it preserves this full phase identity and its coefficient bounds. At the eventual key switch, include the corresponding key-switching error. A deferred schedule can change memory, multiplication cost, and the number/shape of key switches; it does not make the component error disappear.

Equivalence tests must compare immediate and deferred paths after decryption using the same reference variant, and must verify the complete component vector before switching. No speedup is implied.

## 9. Circuit recurrence interface

For a circuit node, retain at least the tuple
[
(M,E,	ext{ciphertext size},	ext{depth},	ext{lift/no-wrap status}).
]
Apply the following symbolic transitions:

- Addition/subtraction, no plaintext wrap:
  [
  M_{out}le M_1+M_2,quad E_{out}le E_1+E_2.
  ]
- Negacyclic plaintext multiplication:
  [
  M_{out}le NM_1M_2.
  ]
- Ciphertext multiplication followed by the stated componentwise scale-and-round:
  use the (E_{mul}) formula in Section 7, with both input (M_i,E_i), and then add the proven key-switch bound if relinearized.
- Plaintext scalar multiplication by integer (a), before modular wrap:
  [
  M_{out}le |a|M,quad E_{out}le |a|E.
  ]

Every node must satisfy the strict decryption condition
[
tE_{out}+rM_{out}<Q/2
]
under the corresponding message representative and lift convention. A circuit is accepted only if every supported intermediate and final node meets its bound.

## 10. RNS equivalence requirement

The RNS implementation must represent the same conceptual modulus (Q) and produce exactly the same result as the arbitrary-precision single-modulus reference for:
- componentwise addition/subtraction;
- tensor multiplication;
- componentwise scale-and-round;
- relinearization/key switching once specified.

The CRT oracle is the independent reference. Approximate base conversion is excluded from the correctness path until a separate error proof is added to the recurrence.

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
