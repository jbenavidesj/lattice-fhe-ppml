# Doctoral Paper 1 — RNS/CRT arithmetic design and exact reference requirements

## Exclusive research identity

This document belongs exclusively to the doctoral thesis Paper 1:

**An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures**

It does not belong to, continue, or import results from the separate complementary publication. All RNS choices, proofs, parameters, and experiments described here must be independently justified for this doctoral Paper 1.

The agreed implementation target is software on general-purpose processors. FPGA, ASIC, and dedicated-hardware implementation are outside scope.

## 1. Purpose and status

This document specifies the mathematical requirements for the RNS/CRT arithmetic layer that will support the doctoral Paper 1's BFV-family construction. It is a design specification, not a claim that RNS-BFV, NTT, base conversion, or end-to-end encryption has already been implemented.

No concrete ring degree, plaintext modulus, ciphertext modulus, RNS limb set, or security level is selected here.

## 2. Ring and RNS basis

The polynomial ring for the ciphertext arithmetic is
\[
R_Q=\mathbb Z_Q[X]/(X^N+1).
\]

Choose pairwise-coprime positive integer limb moduli
\[
q_0,q_1,\ldots,q_{L-1},\qquad q_i\ge 2,
\]
and define
\[
Q=\prod_{i=0}^{L-1}q_i.
\]
The pairwise-coprime requirement makes the Chinese Remainder map a ring isomorphism:
\[
\mathbb Z_Q\cong\prod_{i=0}^{L-1}\mathbb Z_{q_i},
\qquad
R_Q\cong\prod_{i=0}^{L-1}R_{q_i}.
\]
The isomorphism is coefficient-wise. For a polynomial, each RNS limb stores every coefficient reduced modulo its corresponding q_i.

The implementation must validate that the limb moduli are pairwise coprime and that their product Q is the intended ciphertext modulus. A list of moduli without these checks is not a valid RNS basis.

## 3. Canonical residues and exact CRT reconstruction

For each integer coefficient a, the RNS representation is
\[
(a\bmod q_0,\ldots,a\bmod q_{L-1}).
\]
Each stored limb coefficient must be canonical:
\[
0\le a_i<q_i.
\]

CRT reconstruction returns the unique canonical integer in [0,Q-1]. For centered interpretation, define the centered lift by
\[
\operatorname{center}_Q(a)=
\begin{cases}
a,&0\le a\le\lfloor(Q-1)/2\rfloor,\\
a-Q,&\lfloor(Q-1)/2\rfloor<a<Q.
\end{cases}
\]
This convention gives the centered interval \([-\lfloor Q/2\rfloor,\lceil Q/2\rceil-1]\); for even Q, the tie Q/2 is represented by -Q/2. The convention must be implemented consistently. For BFV parameter sets, the selected ciphertext modulus and message embedding must make all decoding bounds unambiguous.

An exact reference oracle must:
- reconstruct the canonical CRT integer without floating-point arithmetic;
- produce the centered lift using the declared convention;
- re-encode the result and verify that every limb residue is recovered;
- test values near 0, Q-1, and the centered boundary;
- reject malformed bases and noncanonical residues.

Because Q may exceed the native integer width, the oracle must use arbitrary-precision integer arithmetic (for example, a Python/Sage reference during research validation). A u128-only implementation must not be presented as a general CRT oracle for a multi-limb Q that can exceed 128 bits.

## 4. Ring operations across limbs

Addition, subtraction, and multiplication in R_Q are performed independently in each limb ring R_{q_i}. The negacyclic relation is
\[
X^N=-1.
\]
For each limb, polynomial multiplication must therefore fold terms of degree at least N with a negative sign and reduce modulo q_i.

The limb-wise result represents the corresponding operation modulo Q because the CRT map is a ring isomorphism. Tests must compare limb-wise operations against the exact big-integer polynomial reference after CRT reconstruction, for small tractable cases and randomized test vectors.

This equivalence validates ring arithmetic only. It does not validate BFV scale-and-round, modulus switching, key switching, or decryption correctness.

## 5. NTT compatibility and its interaction with AsymRed

For a conventional negacyclic NTT of length N over a prime limb modulus q_i, a common sufficient condition is
\[
2N\mid(q_i-1),
\]
so that the field contains a primitive 2N-th root of unity. The implementation must additionally verify the actual root's order and the transform/inverse-transform normalization.

This condition is not by itself a complete NTT proof, and it is not a requirement that may be assumed for arbitrary composite moduli. If composite limb moduli are considered, the required principal-root conditions must be established explicitly.

A useful necessary compatibility filter can be derived for the already-proved AsymRed special form. Suppose
\[
q_i=2^w-\delta,\qquad w\in\{54,55\},
\]
and N is a power of two with 2N dividing 2^w. Then
\[
2N\mid(q_i-1)
\iff 2N\mid(2^w-\delta-1)
\iff \delta\equiv -1\pmod{2N}.
\]
Consequently, any limb in this intersection must have
\[
\delta=2kN-1
\]
for some positive integer k, while also satisfying the AsymRed bound
\[
1\le\delta\le 2^{\lfloor w/2\rfloor}-1.
\]
This is only an arithmetic filter. It does not prove that q_i is prime, that a primitive root has been found, that the AsymRed call-site input bound holds, or that the limb set meets the required BFV modulus size and security constraints. Each condition must still be checked independently.

If N is not a power of two, or 2N does not divide 2^w, use the general congruence test 2N | (2^w-δ-1); do not apply the simplified delta formula.

The final limb set must simultaneously satisfy:
- pairwise coprimality;
- the required CRT product size;
- the selected negacyclic NTT conditions (if NTT is used);
- machine-word and multiplication-accumulator safety;
- the independently derived BFV correctness and security constraints;
- AsymRed's special-form and call-site input-domain conditions, but only for limbs where that optimization is retained.

No limb modulus is selected until these constraints have been checked together.

## 6. AsymRed admissibility must be checked per limb

The existing AsymRed proof supports only its declared special modulus family
\[
q=2^w-\delta,\qquad w\in\{54,55\},
\]
with
\[
1\le\delta\le 2^{\lfloor w/2\rfloor}-1,
\]
and its proven input domain
\[
0\le z\le(q-1)^2.
\]

Therefore, AsymRed is not a generic reduction routine for arbitrary RNS limbs. For each candidate limb q_i, a separate admissibility record must establish:
1. q_i has exactly the required special form and supported word width;
2. its delta lies in the proven range;
3. every call-site operand lies in the proven input domain;
4. the reduction result is canonical and exact;
5. the limb also satisfies the NTT/root requirements, if NTT is used;
6. the limb remains compatible with pairwise coprimality and the selected Q.

If these conditions cannot all be met, use the conventional exact modular-reduction reference for that limb. Do not weaken the AsymRed proof or force an incompatible modulus into the design.

AsymRed is an arithmetic-reduction optimization. It does not reduce BFV noise and does not itself establish FHE security or performance improvement.

## 7. Base conversion and scale-and-round are not ordinary CRT reconstruction

BFV operations may require conversion between RNS bases and scale-and-round operations. These operations must be specified separately from exact CRT reconstruction.

A base-conversion algorithm must state:
- source basis and destination basis;
- whether the desired result is exact, approximate, or corrected;
- the input coefficient range assumed;
- the reconstruction or quotient information retained;
- a proven error bound for any approximation;
- how centered representatives are distinguished;
- how the output is checked against an exact arbitrary-precision oracle.

The BFV scale-and-round operation must be derived for the selected RNS variant. The preliminary single-modulus scale-and-round note is not a proof of an RNS base-conversion algorithm and must not be used as one.

No approximate base conversion is permitted in the correctness path until its error is bounded and incorporated into the BFV decryption-noise analysis.

## 8. Required validation matrix

Before integrating this layer into BFV, implement and test:

1. Basis validation: q_i >= 2 and pairwise coprime.
2. Product validation: exact Q calculation with arbitrary precision.
3. Encode/reconstruct round trips for canonical and centered values.
4. Boundary tests around 0, Q-1, and the centered interval boundary.
5. Limb-wise modular add/subtract/negate against exact reconstruction.
6. Limb-wise negacyclic multiplication against an exact integer reference.
7. Randomized differential tests over small and medium bases.
8. NTT root-order and forward/inverse round-trip tests for every proposed NTT limb.
9. AsymRed admissibility tests for every limb and every intended call-site operand bound.
10. Explicit rejection tests for unsupported moduli, malformed bases, and out-of-domain operands.

The exact oracle and optimized path must be independently implemented so that the optimized path is not merely testing itself.

## 9. Immediate next action

The next implementation task is to validate the exact CRT oracle, then build a parameterized candidate-limb checker. The checker must not select or freeze N, q_i, Q, or t. It should report, for any explicitly supplied candidate, pairwise coprimality, primality (when prime-field NTT is intended), the exact NTT divisibility condition, AsymRed form/range eligibility, and the remaining call-site proof obligations.

It must not yet implement BFV encryption, approximate base conversion, NTT optimization, or AsymRed integration.

## 10. Evidence boundary

A passing RNS/CRT reference test demonstrates only the tested representation and arithmetic properties. It does not demonstrate an end-to-end BFV scheme, decryption correctness under homomorphic evaluation, RLWE security, constant-time execution, side-channel resistance, or performance gains. Those require separate proofs, implementations, and reproducible experiments.
