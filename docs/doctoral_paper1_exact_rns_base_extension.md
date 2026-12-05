# Doctoral Paper 1 — Exact mixed-radix RNS base extension

## Exclusive scope

This work belongs exclusively to the doctoral thesis Paper 1:

**An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures.**

It is separate from the complementary publication. The implementation target remains software on general-purpose processors; no FPGA, ASIC, or dedicated hardware is in scope.

## 1. Purpose and algorithm

The reference implementation is \`tools/reference/rns_exact_base_extension.py\`. It maps the centered representative represented by source RNS basis
\[
Q=\prod_{i=0}^{L-1}q_i
\]
to residues in a mutually coprime target basis
\[
P=\prod_{j=0}^{K-1}p_j.
\]

It uses a mixed-radix (Garner) representation rather than the direct CRT sum. Given canonical source residues \(x_i\), it computes digits \(a_i\) satisfying
\[
x=a_0+a_1q_0+a_2q_0q_1+\cdots+
a_{L-1}\prod_{j=0}^{L-2}q_j,\quad 0\le a_i<q_i,
\]
where \(x\in[0,Q)\) is the canonical CRT representative.

For each target limb \(p_j\), it evaluates this expansion modulo \(p_j\). To obtain the centered lift, it determines whether \(x>Q/2\); in that case it subtracts \(Q\) modulo each target limb. Thus the output is exactly the residue vector of the centered representative in the target basis.

The code uses Python arbitrary-precision integers for exact digit bookkeeping and the centered-range comparison. It avoids the direct CRT-sum reconstruction in the conversion path, but it is not a fixed-width or constant-time implementation.

## 2. Preconditions

- Each source basis must contain pairwise-coprime integer moduli.
- Each target basis must contain pairwise-coprime integer moduli.
- Every source modulus must be coprime to every target modulus.
- Input residues must be canonical: \(0\le x_i<q_i\).
- The source basis must represent the intended integer uniquely in its centered interval.

The target basis does not need to have a particular product size for a pure residue conversion. However, for BFV tensor-product scale-and-round, the separate range conditions on the auxiliary modulus \(P\) in \`doctoral_paper1_extended_basis_reference_scope.md\` must also hold.

## 3. Correctness argument

The mixed-radix digits are computed inductively. At stage \(i\), the previously computed prefix
\[
s_i=\sum_{j=0}^{i-1}a_j\prod_{k=0}^{j-1}q_k
\]
is known modulo \(q_i\). Since the source moduli are pairwise coprime, the prefix product \(\prod_{k=0}^{i-1}q_k\) has an inverse modulo \(q_i\). Therefore
\[
a_i=(x_i-s_i)\left(\prod_{k=0}^{i-1}q_k\right)^{-1}\bmod q_i
\]
is uniquely determined in \([0,q_i)\).

By induction, the resulting digits represent the unique canonical CRT integer \(x\in[0,Q)\). Evaluating the digit expansion modulo any target limb \(p_j\) gives \(x\bmod p_j\). If \(x>Q/2\), replacing \(x\) by \(x-Q\) gives its centered representative and subtracting \(Q\bmod p_j\) yields the correct target residue. This proves exact centered base extension, subject to the stated coprimality and canonical-residue preconditions.

## 4. Validation performed

The algorithm's logic was executed locally against an independent direct-CRT oracle:
- exhaustive centered representatives for small source bases;
- 5,000 deterministic random representatives for a four-limb source basis;
- negative values and both centered-boundary conventions.

The local differential run covered 5,492 values with no mismatches. This was a local execution of the algorithm reproduced from the committed source; it is not a GitHub Actions run and should not be represented as a direct execution of the remote file.

The repository file also contains unit tests for mixed-radix reconstruction, centered conversion, randomized differential checks, canonical-residue rejection, non-coprime-basis rejection, and residue-count validation. Those repository tests have not yet been executed directly from GitHub.

## 5. Limitations

This is an exact reference, not an optimized base-extension kernel. It does not establish:
- fixed-width overflow safety for a Rust/C implementation;
- constant-time behavior or side-channel resistance;
- approximate base-extension error bounds;
- NTT compatibility or root selection;
- BFV key switching, encryption, decryption, or RLWE security;
- performance improvements.

## 6. Next stage

Port the mixed-radix recurrence to a fixed-width limb implementation with explicit overflow checks and a proved bound on every intermediate. Differentially test it against this Python reference on boundary and randomized inputs. Only after that should it be integrated into the \(QP\) BFV tensor/scale pipeline.
