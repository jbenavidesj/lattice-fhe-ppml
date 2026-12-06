# Doctoral Paper 1 — BFV Variant and Coefficientwise Noise Recurrence

## Exclusive scope and status

This specification belongs exclusively to thesis Paper 1:

**An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures.**

It concerns a leveled two-component BFV ciphertext and its three-component tensor product. It does not import claims, parameters, or measurements from the separate complementary paper. The implementation target is software on general-purpose processors; FPGA, ASIC, and dedicated hardware remain outside scope.

This document fixes a symbolic accounting convention for the next reference implementation. It is not a complete scheme specification, security proof, parameter selection, or proof that all implementation details of an RNS-BFV variant have been realized.

## 1. Ring, moduli, representatives, and norm

Let
\[
R=\mathbb Z[X]/(X^N+1),\qquad R_Q=R/QR,
\]
where \(N\geq1\), \(t\geq2\), and \(Q\geq2\). Write
\[
Q=t\Delta+r,\qquad \Delta=\lfloor Q/t\rfloor,\qquad 0\leq r<t.
\]

For an integer polynomial, use the coefficient infinity norm
\[
\|f\|_\infty=\max_{0\leq i<N}|f_i|.
\]
For centered representatives modulo an integer modulus, specify the tie convention once and use it consistently. Let \(\operatorname{cent}_Q\) denote that centered lift. The elementary bound used by the reference ledger is
\[
\|fg\|_\infty\leq N\|f\|_\infty\|g\|_\infty
\]
for negacyclic multiplication. It is conservative and applies to the integer representatives being multiplied, before any modular reduction.

Let the secret polynomial satisfy \(\|s\|_\infty\leq S\). Then
\[
\|s^2\|_\infty\leq NS^2.
\]
No distribution or numerical value for \(S\) is selected here.

## 2. Ciphertext and decryption-phase convention

A two-component ciphertext is \(c=(c_0,c_1)\in R_Q^2\). Its decryption phase is
\[
v(c)=\operatorname{cent}_Q(c_0+c_1s).
\]
For a correctly formed encryption of plaintext representative \(m\in R_t\), the construction must establish, under the chosen lift and modulo convention, an integer-phase relation
\[
c_0+c_1s=\Delta m+e\pmod Q,
\]
where \(e\in R\) is the complete phase error. Define \(E=\|e\|_\infty\). This relation is the interface contract for this recurrence; the exact public-key encryption equations and distributions still need to be specified separately.

For any supported ciphertext, the correctness analysis must bound the centered phase error relative to the intended scaled plaintext, not merely the size of individual ciphertext components.

## 3. Initial encryption and addition/subtraction

Let the initial encryption error obey \(\|e_{\mathrm{enc}}\|_\infty\leq E_{\mathrm{enc}}\), as derived from the exact encryption equations and sampling supports. This document does not invent that value.

If ciphertexts encrypt centered representatives \(m_1,m_2\) with phase errors \(e_1,e_2\), componentwise addition gives the unwrapped phase
\[
\Delta(m_1+m_2)+(e_1+e_2).
\]
Before plaintext reduction, the error bound is
\[
E_{+}\leq E_1+E_2.
\]
Subtraction has the same absolute bound:
\[
E_{-}\leq E_1+E_2.
\]

If the plaintext sum or difference is reduced to a chosen centered representative modulo \(t\), the corresponding multiple of \(t\Delta\) must be accounted for modulo \(Q\), including the discrepancy \(Q-t\Delta=r\). It must not silently be treated as an exact identity unless \(r=0\) or the exact lift relation proves it harmless under the decoding convention.

## 4. Raw tensor product before scale-and-round

For two ciphertexts \(c=(c_0,c_1)\) and \(c'=(c'_0,c'_1)\), form
\[
d_0=c_0c'_0,\qquad
d_1=c_0c'_1+c_1c'_0,\qquad
d_2=c_1c'_1.
\]
The tensor ciphertext has three components and its phase polynomial is
\[
d_0+d_1s+d_2s^2=(c_0+c_1s)(c'_0+c'_1s)\pmod Q.
\]

Using the phase relations
\[
v_1=\Delta m_1+e_1,\qquad v_2=\Delta m_2+e_2,
\]
the formal unscaled product is
\[
v_1v_2=\Delta^2m_1m_2+
\Delta(m_1e_2+m_2e_1)+e_1e_2.
\]
This identity is an integer-polynomial identity for the chosen lifts. It does not by itself specify how modular wraparound in each tensor component is prevented; the exact Q/P lift-range conditions and reconstruction contract remain mandatory.

If \(\|m_i\|_\infty\leq M_i\) and \(\|e_i\|_\infty\leq E_i\), a conservative coefficient bound for the non-message part before scale is
\[
E_{\mathrm{prod,unscaled}}
\leq N\Delta(M_1E_2+M_2E_1)+NE_1E_2.
\]
This is a bound on the phase cross-terms in the unscaled integer product, not yet the final BFV decryption-noise bound.

## 5. Exact plaintext-product lift and floor-scale discrepancy

Let \(m_1,m_2\) be the selected centered integer plaintext lifts. Let \(m_{12}\) be the selected centered representative of their product modulo \(t\), and define the integer polynomial quotient \(k\) coefficientwise by
\[
m_1m_2=m_{12}+tk.
\]
The quotient depends on the exact polynomial multiplication and the chosen centered representative; it must be computed or bounded for the declared plaintext domain.

Set \(\alpha=t/Q\). The deterministic discrepancy between the scaled message product and the desired scaled plaintext is
\[
\eta=\alpha\Delta^2m_1m_2-\Delta m_{12}.
\]
Using \(Q=t\Delta+r\), equivalently
\[
\eta=-\frac{\Delta r}{Q}m_{12}
+\left(\frac{t^2\Delta^2}{Q}-\Delta t\right)k
+\left(\frac{t^2\Delta^2}{Q}\right)k
\]
is not a useful simplification; the implementation and proof should retain the defining exact expression for \(\eta\), or simplify it algebraically with care. In particular, do not assume \(t\Delta=Q\), and do not discard the plaintext quotient \(k\). The coefficient bound \(E_\eta=\|\eta\|_\infty\) must be derived from the declared message domain and quotient range.

For clarity, the exact expression to use in code and proof is
\[
\boxed{\eta=\frac{t\Delta^2}{Q}(m_{12}+tk)-\Delta m_{12}.}
\]
This explicitly exposes both the floor-scale remainder and plaintext modular reduction.

## 6. Componentwise scale-and-round and its error

The reference implementation currently scales each tensor component separately. For each \(j\in\{0,1,2\}\), write the exact integer relation
\[
\widehat d_j=\operatorname{round}(\alpha d_j)=\alpha d_j+\rho_j,
\]
where the rounding rule is specified (the current reference uses nearest rounding with ties away from zero). For exact real rounding,
\[
\|\rho_j\|_\infty\leq\frac12.
\]
This statement applies only when the same exact integer coefficient is scaled and rounded; an RNS approximate base-extension error must be added separately if introduced later.

After recombination with the secret, the rounding contribution is
\[
\rho_0+\rho_1s+\rho_2s^2.
\]
Using the declared coefficient bounds on \(s\), a conservative bound is
\[
E_{\mathrm{round}}
\leq\frac12+\frac{N S}{2}+\frac{N^2S^2}{2}.
\]
This follows from the negacyclic product inequality twice. It is a bound on the phase contribution of the three componentwise rounding errors; it is not interchangeable with a single rounding of the already-decrypted phase.

## 7. Combined symbolic multiplication recurrence

Assuming the exact Q/P tensor reconstruction returns the intended centered integer tensor coefficients, and assuming no additional approximate base-extension error, the scaled phase error relative to \(\Delta m_{12}\) is bounded by
\[
E_{\mathrm{mul}}
\leq \frac{t}{Q}
\left[N\Delta(M_1E_2+M_2E_1)+NE_1E_2\right]
+E_\eta+E_{\mathrm{round}}.
\]
Here \(E_\eta\) bounds the deterministic plaintext-product lift/floor-scale discrepancy from Section 5. If an implementation uses approximate base extension, add its proven phase-domain contribution; do not set it to zero by assumption.

This recurrence is deliberately symbolic. A valid instantiation must state the message bounds \(M_i\), error bounds \(E_i\), secret bound \(S\), quotient bound for \(k\), and the exact Q/P range hypotheses. If the scale-and-round algorithm changes, this recurrence must be re-derived.

## 8. Decryption correctness and margin

For a final ciphertext intended to encode centered plaintext \(m\), let the complete centered decryption phase be
\[
v=\Delta m+e_{\mathrm{final}}\pmod Q,
\qquad \|e_{\mathrm{final}}\|_\infty\leq E_{\mathrm{final}}.
\]
If \(\|m\|_\infty\leq M\), a sufficient coefficientwise nearest-rounding condition for the convention \(\Delta=\lfloor Q/t\rfloor\) is
\[
tE_{\mathrm{final}}+Mr<Q/2.
\]
The strict correctness margin is
\[
\mu=Q/2-(tE_{\mathrm{final}}+Mr)>0.
\]
The implementation must verify this strict inequality for every supported circuit and every coefficient bound. Equality is not accepted. This criterion is a sufficient decoding condition under the stated convention; it is not a security estimate.

## 9. RNS and implementation obligations

The symbolic recurrence assumes exact integer semantics. The implementation must separately establish:
- the Q and P bases and all pairwise-coprimality/range conditions;
- exact centered Q-to-P lifting of each ciphertext component;
- exact tensor coefficient reconstruction in QP;
- exact scale-and-round semantics and the output residues modulo Q;
- no unaccounted wraparound at any intermediate stage;
- checked arithmetic or arbitrary precision for every bound calculation.

The current Q/P toy reference and componentwise scale-and-round tests validate only their stated test domains. They do not validate arbitrary parameter sets or approximate RNS base extension.

## 10. Explicit exclusions and next implementation gate

This recurrence does not yet include key-switching/relinearization error, deferred-relinearization schedules, bootstrapping, a concrete encryption distribution, an RLWE security estimate, or a final parameter set. Those remain separate obligations.

Before writing a Rust recurrence module, review and freeze the exact plaintext representative/tie convention and define a computable bound for the quotient polynomial \(k\) over the supported message domain. Then implement the symbolic ledger with checked arithmetic and tests against a direct arbitrary-precision oracle.

No speedup, constant-time, side-channel-resistance, or cryptographic-security claim follows from this specification.
