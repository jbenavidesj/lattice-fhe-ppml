# AsymRed: correctness proof and implementation bounds

## Scope

This note documents the scalar reference routine in \`asymred.rs\`. It proves the mathematical result under the public input checks enforced by \`asym_red\`; it does not establish constant-time behavior, side-channel resistance, or a security property for an FHE construction.

Let

- \(w \in \{54,55\}\),
- \(B = 2^w\),
- \(q = B - \delta\),
- \(1 \le \delta \le 2^{\lfloor w/2 \rfloor}-1\), and
- \(0 \le z \le (q-1)^2\).

The checked wrapper rejects inputs outside these conditions.

## Two-fold reduction

Write the Euclidean decompositions

\[
z = z_h B + z_l, \qquad 0 \le z_l < B,
\]
\[
t_1 = z_h\delta + z_l = t_{1,h}B+t_{1,l}, \qquad 0 \le t_{1,l}<B.
\]

Since \(q=B-\delta\), we have \(B \equiv \delta \pmod q\). Therefore

\[
z \equiv z_h\delta+z_l=t_1 \pmod q.
\]

Applying the same identity to the second decomposition gives

\[
t_1 \equiv t_{1,h}\delta+t_{1,l}=t_2 \pmod q.
\]

Consequently, \(z \equiv t_2 \pmod q\).

## Bound on the second-fold value

Because \(z \le (q-1)^2 < B^2\), its high word satisfies \(z_h < B\). Also \(z_l \le B-1\). Thus

\[
t_1=z_h\delta+z_l
\le (B-1)\delta+(B-1)
=(B-1)(\delta+1)
<B(\delta+1).
\]

It follows that \(t_{1,h}=\lfloor t_1/B\rfloor \le \delta\). Since \(t_{1,l}\le B-1\),

\[
0\le t_2=t_{1,h}\delta+t_{1,l}
\le \delta^2+B-1.
\]

For both supported widths, the permitted delta bound implies

\[
\delta^2+2\delta\le B-1.
\]

For \(w=54\), the largest permitted delta is \(2^{27}-1\), for which the left side is \(2^{54}-1=B-1\). For \(w=55\), the same largest delta is permitted and the left side \(2^{54}-1\) is strictly less than \(B-1=2^{55}-1\).

Rearranging gives

\[
t_2\le \delta^2+B-1
\le 2B-2\delta-2
=2q-2
<2q.
\]

Hence \(t_2\) lies in \([0,2q)\). A single conditional subtraction of \(q\) therefore produces the unique canonical residue in \([0,q-1]\), while preserving congruence to \(z\) modulo \(q\).

## Machine-integer bounds

The proof gives \(t_2<2q<2^{56}\) for the supported widths. Therefore \(t_2\) fits in \`u64\`. Both \(t_2\) and \(q\) are below \(2^{56}\), so their signed difference fits in \`i64\`. The wrapper's checks also ensure the shifts use only the supported widths and that the modulus identity is satisfied before calling the unchecked kernel.

## What this proof does not claim

- It is a correctness argument for the stated scalar input domain, not a security proof.
- It does not certify constant-time execution on any compiler, processor, or target.
- It does not establish performance or hardware suitability.
- The randomized and boundary tests in \`asymred.rs\` are empirical checks and supplement, but do not replace, this argument.
