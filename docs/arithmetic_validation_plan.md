# Arithmetic validation plan — pre-BFV reference tests

## Purpose and status

This document defines deterministic reference tests for the plaintext arithmetic that will later be used by the doctoral BFV implementation. These are arithmetic reference tests, not BFV encryption tests, ciphertext-noise tests, security evidence, or performance benchmarks.

The scalar polynomial workload and the general negacyclic ring multiplication workload are deliberately separate. Passing one does not imply passing the other.

## 1. Scalar integer polynomial evaluation

Use the provisional domain:

- Input: integer \(x\) with \(|x|\le10\).
- Public coefficients: integers \(a_0,a_1,a_2,a_3\) with \(|a_j|\le10\).
- Degree: at most three.
- Evaluation: Horner's rule.

Reference polynomial:

\[
f_+(x)=10+10x+10x^2+10x^3.
\]

Expected exact results:

| Input \(x\) | Expected \(f_+(x)\) |
|---:|---:|
| -10 | -9090 |
| -1 | 0 |
| 0 | 10 |
| 1 | 40 |
| 10 | 11110 |

For the maximum positive input, the Horner intermediates are:

\[
h_3=10,\quad h_2=110,\quad h_1=1110,\quad h_0=11110.
\]

Second reference polynomial:

\[
f_{\pm}(x)=10-10x+10x^2-10x^3.
\]

Expected boundary results:

\[
f_{\pm}(10)=-9090,\qquad f_{\pm}(-10)=11110.
\]

The largest absolute result in this profile is 11110. Thus \(t>22220\) is a sufficient plaintext no-wrap lower bound for this scalar workload, but not a final BFV parameter or a decryption-correctness proof.

The reference evaluator should compute both:
1. Horner evaluation using integer arithmetic.
2. Direct evaluation using the sum \(\sum_{j=0}^{3}a_jx^j\).

For every test input, the two results must agree exactly. Tests should include all integer inputs from -10 through 10 and deterministic coefficient patterns, including all-positive, alternating-sign, zero, and single-nonzero-coefficient cases.

## 2. General negacyclic polynomial multiplication

Use \(N=4\) solely as a small hand-checkable reference dimension. This is not a proposed cryptographic ring degree.

Let

\[
A(X)=1+2X+3X^2+4X^3,
\]
\[
B(X)=5+6X+7X^2+8X^3.
\]

Their ordinary product has coefficients

\[
5+16X+34X^2+60X^3+61X^4+52X^5+32X^6.
\]

In the quotient ring \(\mathbb Z[X]/(X^4+1)\), use \(X^4=-1\), so

\[
X^4\mapsto-1,\quad X^5\mapsto-X,\quad X^6\mapsto-X^2.
\]

The expected negacyclic product is therefore

\[
A(X)B(X)\bmod(X^4+1)
=-56-36X+2X^2+60X^3.
\]

The coefficient vector in ascending degree order must be exactly

\[
[-56,-36,2,60].
\]

Additional structural checks:

- \(X^3\cdot X=-1\) in this ring.
- \(X^4=-1\).
- Multiplication by the constant polynomial 1 leaves a polynomial unchanged.
- Multiplication by the zero polynomial returns zero.
- Negacyclic multiplication is commutative.
- The implementation agrees with an independent reference that first computes the full integer convolution and then folds each term of degree \(k\ge N\) with sign \((-1)\) for each wrap by \(N\).

## 3. Required test discipline

- Use exact integer arithmetic in the reference implementation; do not use floating-point values.
- Compare complete coefficient vectors, not only a checksum or aggregate.
- Include boundary and sign-sensitive cases.
- Keep scalar polynomial evaluation tests separate from nonconstant ring multiplication tests.
- Record the language/compiler version and exact test output when executable tests are later run.
- Do not describe these reference tests as BFV end-to-end tests.

## 4. What passing these tests establishes

Passing the scalar tests establishes agreement between two exact-integer evaluation methods on the stated finite domain.

Passing the ring tests establishes correctness of the tested negacyclic multiplication implementation against the specified integer reference cases.

Neither result establishes:
- a BFV encryption/decryption implementation;
- homomorphic correctness or ciphertext-noise bounds;
- a security level or hardness estimate;
- constant-time behavior or side-channel resistance;
- compatibility with a selected NTT or ciphertext modulus;
- integration of AsymRed into BFV.

These claims require separate construction, proofs, and executable evidence.
