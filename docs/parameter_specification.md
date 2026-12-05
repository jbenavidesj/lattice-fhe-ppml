# Doctoral FHE parameter specification — working draft

## Purpose and status

This document records the current design baseline for the doctoral Paper 1 project. It is not a finalized cryptographic parameter set. Items marked **open** must be resolved before implementation or security claims are made.

The project targets software on general-purpose processors. It is distinct from the complementary RNS-BFV publication.

## 1. Selected arithmetic semantics and scheme

**Selected direction: exact-integer FHE, with BFV as the primary construction.**

BGV remains a possible alternative for a later, limited technical comparison. It is not a second implementation target at this stage. CKKS is not part of the current scope because it provides approximate rather than exact arithmetic semantics and would broaden the project.

The choice of BFV provides a concrete basis for studying exact modular arithmetic, decryption correctness, and noise growth under homomorphic operations. This selection does not by itself establish a secure or complete FHE construction; the full parameter set, distributions, correctness analysis, and security estimate remain to be specified.

## 2. Polynomial ring and plaintext representation

The negacyclic polynomial ring baseline is

\[
R_q = \mathbb{Z}_q[X]/(X^N+1),
\]

with plaintext ring

\[
R_t = \mathbb{Z}_t[X]/(X^N+1).
\]

The polynomial degree \(N\) is intended to be a power of two. Its exact value remains **open**.

A plaintext message is represented as a polynomial of degree less than \(N\),

\[
m(X)=\sum_{i=0}^{N-1}m_iX^i,
\]

where each coefficient is an integer encoded modulo the plaintext modulus \(t\). Signed coefficients use the centered representative interval

\[
-\left\lfloor\frac{t}{2}\right\rfloor
\le m_i \le
\left\lfloor\frac{t-1}{2}\right\rfloor.
\]

Thus, the initial data model is a vector of up to \(N\) signed integer coefficients. A scalar can be represented in the constant coefficient, and structured vectors can occupy multiple coefficients. Application-specific packing or SIMD batching is not assumed in this first design stage.

## 3. Initial arithmetic functionality

The first implementation target is limited to:

1. Homomorphic addition of plaintext polynomials.
2. Homomorphic subtraction of plaintext polynomials.
3. Homomorphic multiplication in the negacyclic ring, using \(X^N=-1\).
4. Composition of these operations in arithmetic circuits of explicitly bounded depth and magnitude.

Division and approximate numerical operations are outside the initial scope. Bootstrapping and SIMD batching are also excluded unless later justified by the design.

For coefficient vectors, addition and subtraction are coefficient-wise modulo \(t\). Multiplication is negacyclic polynomial convolution: terms of degree at least \(N\) are folded back using \(X^N=-1\).

## 4. Exact-integer interpretation and no-wrap condition

BFV plaintext arithmetic is modular. It agrees with ordinary signed-integer arithmetic only while every intermediate coefficient has a unique intended centered representative and no modular wraparound occurs.

Suppose the absolute values of all coefficients of two input polynomials are bounded by \(A\) and \(B\). Conservative coefficient bounds are:

| Operation | Bound on the absolute value of each output coefficient |
|---|---:|
| Addition | \(A+B\) |
| Subtraction | \(A+B\) |
| Negacyclic multiplication | \(NAB\) |

The multiplication bound follows because each output coefficient is a signed sum of at most \(N\) products, each bounded in absolute value by \(AB\).

For a circuit, these bounds must be propagated operation by operation. Let \(M\) be a proven upper bound on the absolute value of every coefficient at every intermediate stage. A sufficient plaintext no-wrap condition is

\[
2M < t.
\]

This ensures that all such integer coefficients fit unambiguously in the centered representative interval. The condition is a plaintext representation requirement; it does **not** by itself guarantee BFV decryption correctness. The ciphertext noise bound must be analyzed separately for the selected BFV variant and parameters.

The initial exactness claim must therefore be limited to a stated input domain and a stated family of circuits for which both the plaintext no-wrap condition and the BFV decryption-correctness condition have been proved.

## 5. Provisional arithmetic-circuit profile

The reference workload will be described symbolically before any numerical limits are chosen:

- Input coefficient bound: \(|m_i|\le B_0\).
- Multiplication gates: binary polynomial multiplications in the negacyclic ring.
- Multiplicative depth: at most \(D\), where depth counts the maximum number of multiplication gates on any input-to-output path.
- Addition/subtraction: permitted, but the number of terms combined at each addition node and the overall circuit structure must be bounded.
- Every intermediate node must have a propagated coefficient-magnitude bound.

For a multiplication node with input coefficient bounds \(A\) and \(B\), its output bound is \(NAB\). For an addition or subtraction node, if its two input bounds are \(A\) and \(B\), its output bound is \(A+B\). These recurrences are to be applied to the actual circuit graph, including all intermediate values.

As a reference calculation only, consider a path of \(D\) successive multiplication gates, with no additions on that path and with both operands at each level bounded by the same preceding bound. Define \(B_{d+1}=N B_d^2\), with \(B_0\) as the input bound. Then

\[
B_D\le N^{2^D-1}B_0^{2^D}.
\]

This expression is **not** a general bound for circuits containing arbitrary additions. Addition fan-in and circuit structure must be included in the node-by-node bound propagation. It also bounds plaintext coefficient magnitudes only; it is not a BFV ciphertext-noise analysis.

The numerical values of \(B_0\), \(D\), addition fan-in, and total circuit size remain **open**. They must be selected from a defensible target workload rather than chosen to make a desired modulus fit.

## 6. Initial application: homomorphic evaluation of integer polynomials

The first application-level workload is evaluation of a public univariate integer polynomial on a secret integer input:

\[
f(x)=a_0+a_1x+\cdots+a_dx^d,
\]

where the coefficients \(a_j\) are public integers and the input \(x\) is encrypted. The intended output is an encryption of the ordinary integer value \(f(x)\), provided all plaintext no-wrap and BFV decryption-correctness conditions hold.

The evaluator can use Horner's rule:

\[
f(x)=a_0+x(a_1+x(a_2+\cdots+x a_d)).
\]

For a declared input domain \(|x|\le X\) and coefficient bound \(|a_j|\le A\), define the partial Horner values by

\[
h_d=a_d,\qquad h_j=xh_{j+1}+a_j.
\]

A conservative magnitude recurrence is

\[
Y_d=A,\qquad Y_j\le X Y_{j+1}+A.
\]

Consequently, the output has the sufficient bound

\[
|f(x)|\le A\sum_{k=0}^{d}X^k.
\]

The bound applies to all partial values as well when \(X\ge0\) and \(A\ge0\), because the recurrence is monotone. The plaintext modulus must be selected so that every partial value has a unique centered representation; a sufficient condition is \(2Y_0<t\), where \(Y_0\) is the bound produced by the recurrence. BFV ciphertext noise and decryption correctness require a separate analysis.

In the Horner circuit, multiplication depth is at most \(d\) when each multiplication by the encrypted input is a ciphertext-ciphertext multiplication. Public coefficients are applied as plaintext constants; the precise BFV implementation and its noise effects must be specified. The circuit also contains additions of public constants.

**Important scope distinction:** when the encrypted scalar \(x\) and the coefficients \(a_j\) are embedded as constant polynomials, the computation remains in the constant-coefficient subring. This workload tests scalar integer polynomial evaluation, but it does not exercise general negacyclic polynomial convolution. General ring multiplication must therefore be validated separately with nonconstant polynomial inputs.

The initial workload parameters \(X\), \(A\), and \(d\) remain **open**. They must be selected from a meaningful target computation and then used to derive \(t\), rather than selected retrospectively to fit a preferred modulus.


## 7. Provisional scalar polynomial-evaluation test profile

For a first reproducible arithmetic test, use the following **provisional workload profile**:

- Encrypted scalar input: \(|x|\le X=10\).
- Public polynomial coefficients: \(|a_j|\le A=10\).
- Maximum polynomial degree: \(d=3\).
- Evaluation algorithm: Horner's rule.
- Maximum multiplication depth: three ciphertext-ciphertext multiplication levels in the conservative circuit model.

For

\[
f(x)=a_0+a_1x+a_2x^2+a_3x^3,
\]

the conservative coefficient/value bound is

\[
|f(x)|\le 10(1+10+10^2+10^3)=11110.
\]

The Horner partial values are bounded by the same geometric-series recurrence; the largest bound is 11110. Therefore, the sufficient plaintext no-wrap condition for this profile is

\[
t>2\cdot11110=22220.
\]

This is a **workload-derived lower bound only**, not a final choice of plaintext modulus. The selected \(t\) must also be compatible with the chosen BFV variant and its correctness analysis. In particular, this calculation says nothing by itself about ciphertext noise, security, or whether the eventual ciphertext modulus \(q\) is adequate.

The profile is intended as a small functional test domain, not as a claim that cubic evaluation is the final application workload. Its parameters may be revised if a concrete target application justifies a different domain or circuit.

**Representation caveat:** embedding \(x\) and all \(a_j\) as constant polynomials tests scalar integer polynomial evaluation in the constant-coefficient subring. It does not test general negacyclic convolution. A separate ring-level test must use nonconstant polynomial operands and verify the signed wrap rule \(X^N=-1\).


## 8. Previously discussed reference points

The earlier project discussions included these illustrative points:

| Polynomial degree | Approximate modulus bit length | Status |
|---:|---:|---|
| \(N=4096\) | \(\log_2 q\approx109\) | Reference point only |
| \(N=8192\) | \(\log_2 q\approx218\) | Reference point only |

These are not exact moduli, do not specify prime factors or an RNS basis, and do not establish a security level. They must not be treated as finalized BFV parameters or imported from the separate complementary RNS-BFV paper.

## 9. NTT compatibility conditions

If an NTT is used for multiplication in \(R_q\), the selected modulus (or each modulus in a future multi-modulus representation) must support a primitive \(2N\)-th root of unity with the required properties. For a prime modulus, a standard sufficient condition is

\[
2N \mid (q-1).
\]

The transform convention, root construction, inverse scaling, and modular arithmetic requirements must be specified and tested. A modulus of the form \(q=2^w-\delta\) is not automatically NTT-compatible.

## 10. Relationship to AsymRed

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

## 11. BFV construction details — open decisions

The following details are not yet fixed:

- exact BFV variant and parameterization;
- exact ring degree \(N\);
- modulus architecture: one modulus or a rigorously specified multi-modulus/RNS basis;
- exact modulus values and NTT compatibility, if NTT is selected;
- secret-key and error distributions and their parameters;
- exact plaintext modulus \(t\), selected from a declared coefficient range and circuit bound;
- ciphertext and evaluation-key representations;
- decryption correctness condition and noise budget;
- multiplication, relinearization, key switching, and any decision about bootstrapping;
- security assumption and a defensible security estimate using a recognized methodology.

A simplified LWE relation such as \(\mathbf c=\mathbf a\mathbf s+\mathbf e\pmod q\) is not, by itself, a complete BFV encryption scheme or FHE construction.

## 12. Decisions required before implementation

The next design review must settle, in order:

1. Intended application-level input range, coefficient range, and polynomial degree.
2. Exact ring degree \(N\), with rationale.
3. Plaintext modulus \(t\), sufficient for the proven no-wrap bound.
4. Exact ciphertext-modulus architecture and values.
5. NTT/transform requirements and compatibility, if NTT is selected.
6. Secret, error, ciphertext, and evaluation-key distributions/representations.
7. BFV decryption correctness/noise analysis and a security estimate.
8. The precise interface and proven operand bounds for any AsymRed call sites.

Until these decisions are resolved, the repository should describe AsymRed as a verified scalar arithmetic component under its stated bounds, not as an integrated BFV subsystem.

## 13. Scope guardrails

- Preserve the doctoral Paper 1 title and lattice-based FHE direction.
- Primary scheme: BFV; BGV is only a possible later comparison.
- Represent plaintexts initially as polynomials with signed integer coefficients.
- Use integer polynomial evaluation as the first application-level workload.
- Claim exact integer semantics only within a proven no-wrap domain and after BFV decryption correctness is established.
- Keep the implementation target to software on general-purpose processors.
- Do not add FPGA, ASIC, or dedicated-hardware work.
- Keep this project separate from the complementary RNS-BFV paper.
- Do not claim end-to-end FHE functionality, security, constant-time execution, or performance before the corresponding construction and evidence exist.
