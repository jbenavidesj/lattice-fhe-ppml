# Doctoral Paper 1 — Extended-basis BFV scale-and-round reference

## Exclusive identity

This document belongs only to the doctoral thesis Paper 1:

**An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures**

It is not part of the separate complementary publication. The target remains software on general-purpose processors; no FPGA, ASIC, or dedicated hardware is included.

## 1. Purpose

The file \`tools/reference/bfv_rns_extended_scale_reference.py\` is an exact-arithmetic model for checking the range conditions and output of the BFV tensor-product scale-and-round operation using an auxiliary modulus basis.

It is a **reference oracle**, not an optimized RNS base-extension implementation. It reconstructs exact integers with arbitrary-precision CRT, performs the exact scale-and-round, and re-encodes the result. It therefore validates mathematical range and representation semantics without demonstrating the speed or memory behavior of a production RNS implementation.

## 2. Input and output bases

Let
\[
Q=\prod_i q_i,\qquad P=\prod_j p_j,
\]
where all moduli in the combined basis are pairwise coprime. The extended basis represents residues modulo \(QP\).

The input ciphertext coefficients are fixed centered representatives satisfying
\[
|c_{j,k}|\le Q/2.
\]
For ring dimension \(N\), a coefficient of a negacyclic product of two such polynomials is bounded by
\[
NQ^2/4.
\]
The middle tensor component is a sum of two such products, so each tensor coefficient obeys
\[
|d_{j,k}|\le NQ^2/2,\qquad j=0,1,2.
\]

To reconstruct the original integer tensor coefficients uniquely from basis \(QP\), it is sufficient that
\[
QP>NQ^2,\quad\text{equivalently}\quad P>NQ.
\]

## 3. Scale range in auxiliary basis P

The scaled coefficient is
\[
\widehat d_{j,k}=\left\lfloor\frac{t}{Q}d_{j,k}\right\rceil,
\]
using nearest-integer rounding with ties toward positive infinity in this reference.

Since the rounding error is at most \(1/2\),
\[
|\widehat d_{j,k}|
\le \frac{t}{Q}\frac{NQ^2}{2}+\frac12
=\frac{tNQ}{2}+\frac12.
\]
Thus a sufficient condition for the scaled integer to be uniquely represented by its centered residue in basis \(P\) is
\[
P>tNQ+1.
\]
For positive integer \(t\), this also implies the tensor-lift condition \(P>NQ\).

These are conservative sufficient bounds for the stated input coefficient range and componentwise tensor construction. They are not parameter recommendations and do not establish that a particular production basis-extension algorithm satisfies its own correction requirements.

## 4. What the reference checks

The Python reference:
1. validates pairwise coprimality of the Q and P limbs;
2. constructs the exact extended modulus \(QP\);
3. encodes each unreduced tensor coefficient into the combined basis;
4. reconstructs its centered integer and checks that no lift wrap occurred;
5. performs exact integer scale-and-round by \(t/Q\);
6. checks that the scaled integer is uniquely represented in centered basis P;
7. reduces/re-encodes the result into basis Q;
8. compares the resulting Q residues against a direct arbitrary-precision scale-and-round oracle.

The tests include signed boundary values, rejection of insufficient P, rejection of non-coprime bases, random tensor coefficients, and tensor coefficients produced by actual negacyclic products of centered ciphertext-component vectors.

## 5. What it does not check

It does not implement or validate:
- an efficient RNS base-extension algorithm;
- approximate base conversion and its correction terms;
- NTT arithmetic or root selection;
- BFV key generation, encryption, decryption, or relinearization;
- the RLWE security of any parameters;
- constant-time behavior, side-channel resistance, or performance.

The reference must not be described as a production RNS implementation or as evidence of a speedup.

## 6. Next engineering stage

After the exact oracle and range tests are independently executed and reviewed, implement a separate limb-wise extended-basis conversion routine. That routine must be different from the oracle and must be compared coefficient-by-coefficient against it, including adversarial values near both centered range boundaries. Only then can the project evaluate whether the exact method is practical and whether a corrected approximate conversion is necessary.

No cryptographic parameters are frozen by this document.
