# Multi-Precision Exact RNS Base Extension — Design

**Project:** Doctoral thesis Paper 1  
**Paper title:** *An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures*  
**Status:** Design specification; not an implementation or validation result.

## 1. Purpose

The current Rust prototype in `src/rns_exact_base_extension.rs` reconstructs the source-basis product in `u128`. That is useful for bounded tests, but it cannot represent the product of a realistic multi-prime RNS basis once the number or size of limbs grows.

This specification defines the next implementation step: an exact, multi-precision reference path for centered RNS base extension. It belongs only to doctoral Paper 1.

## 2. Mathematical setting

Let the source basis be pairwise-coprime positive integers
\[
\mathcal Q=(q_0,\ldots,q_{k-1}),\qquad
Q=\prod_{i=0}^{k-1}q_i.
\]
An input is a canonical residue vector
\[
(r_0,\ldots,r_{k-1}),\qquad 0\le r_i<q_i,
\]
representing the unique integer \(x\in[0,Q-1]\) satisfying
\(x\equiv r_i\pmod{q_i}\).

Use the centered interval
\[
\mathcal I_Q=
[-\lfloor Q/2\rfloor,\;\lceil Q/2\rceil-1].
\]
Thus the centered representative is \(x\) when
\(x\le\lfloor(Q-1)/2\rfloor\), and \(x-Q\) otherwise.
For even \(Q\), the residue \(Q/2\) is represented by \(-Q/2\).

For a target modulus \(p>1\), the required output is the centered integer reduced modulo \(p\).

## 3. Exact mixed-radix reconstruction

Compute mixed-radix digits \(d_i\) such that
\[
x=d_0+d_1q_0+d_2q_0q_1+\cdots+
d_{k-1}\prod_{j=0}^{k-2}q_j,
\qquad 0\le d_i<q_i.
\]

One standard sequential recurrence is:

1. Set \(v_i^{(0)}=r_i\).
2. At stage \(i\), set \(d_i=v_i^{(i)}\).
3. For each \\(j>i\\), update
   \\[
   v_j^{(i+1)}=
   (v_j^{(i)}-d_i)q_i^{-1}
   \\pmod{q_j}.
   \\]
   Here the inverse is the modular inverse of the single source modulus \\(q_i\\) modulo \\(q_j\\). The accumulated prefix has already been divided out by the preceding stages; applying its inverse again would be incorrect.

The exact recurrence and its indexing must be independently checked against the CRT oracle before coding is accepted. In particular, the implementation must not assume that a machine-word product of source moduli fits in a native integer.

## 4. Target evaluation without constructing a giant integer

For each target modulus \(p\), evaluate the mixed-radix expansion by Horner's rule:
\[
y_p=d_{k-1},\qquad
y_p\leftarrow(y_pq_i+d_i)\bmod p
\quad(i=k-2,\ldots,0).
\]
This gives \(x\bmod p\) using bounded modular operations.

To obtain the centered result, determine whether \(x\) lies above the centered threshold. A multi-precision comparison path may construct \(x\) and \(Q\) in a fixed-width limb representation and compare
\[
x>\lfloor(Q-1)/2\rfloor.
\]
If the value is negative, return
\[
(y_p-(Q\bmod p))\bmod p.
\]
The product \(Q\bmod p\) can be accumulated limb-by-limb without constructing \(Q\) as a native integer.

## 5. Multi-precision representation

The reference implementation should use a simple unsigned little-endian limb vector, with an explicitly documented limb width (initially 32 bits for portability). Required primitives:

- normalize leading zero limbs;
- compare two nonnegative integers;
- add and subtract with explicit carry/borrow;
- multiply by one machine-word modulus with checked carry propagation;
- divide by two;
- compute a remainder modulo a machine-word modulus using a sufficiently wide intermediate;
- construct the source product and the mixed-radix canonical value exactly.

No silent truncation or wrapping is permitted. Every operation must either return an exact result or an explicit error.

This is a reference implementation first. It is not claimed to be constant-time, side-channel resistant, or production-ready.

## 6. Important admissibility distinction

Pairwise coprimality is required among the source moduli for unique CRT reconstruction. It is not, by itself, mathematically required for reducing an already determined integer modulo a target modulus. Therefore, the implementation should not reject a target modulus merely because it shares a factor with a source modulus, unless a later algorithmic optimization explicitly requires that condition.

The current bounded Rust prototype's source/target coprimality check must be reviewed before reusing it as the contract for the multi-precision reference path.

## 7. Required validation

The multi-precision implementation must be checked against the independent arbitrary-precision CRT oracle, not merely against a second code path sharing the same recurrence.

Minimum test groups:

1. Exhaustive small pairwise-coprime source bases and all canonical residue tuples.
2. Randomized source bases with products exceeding 128 bits.
3. Boundary values around \(0\), \(\lfloor Q/2\rfloor\), and \(Q-1\).
4. Even- and odd-product centered interval cases.
5. Multiple target moduli, including a target sharing a factor with a source modulus.
6. Invalid source bases (non-coprime moduli), zero/one moduli, and malformed residue vectors.
7. Limb carry, borrow, normalization, multiplication, division-by-two, and remainder edge cases.
8. Differential checks for every target output against the independent oracle.

Record compiler, toolchain, test command, test count, and exact result. Until those tests are actually run, status remains **pending**.

## 8. Scope and limitations

This design addresses exact reference base extension only. It does not establish BFV decryption correctness, noise bounds, security, constant-time behavior, NTT compatibility, performance, or an optimized RNS base-conversion algorithm. Those require separate proofs and measurements within doctoral Paper 1.
