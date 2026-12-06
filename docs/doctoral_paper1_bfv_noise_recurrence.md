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

If the plaintext sum or difference is reduced coefficientwise to a chosen centered representative, write
\\[
m_1\\pm m_2=m_{\\pm}+t\\ell_{\\pm},
\\]
where \\(\\ell_{\\pm}\\) is the integer quotient polynomial. Since \\(t\\Delta=Q-r\\), the phase relative to \\(\\Delta m_{\\pm}\\), modulo \\(Q\\), includes the deterministic correction \\(-r\\ell_{\\pm}\\). Thus a valid bound is
\\[
E_{\\pm}\\leq E_1+E_2+rL_{\\pm},\\qquad
L_{\\pm}\\geq\\|\\ell_{\\pm}\\|_\\infty.
\\]
The quotient bound must be derived from the supported message domain. Omitting this term is justified only when the quotient is zero, \\(r=0\\), or a separate exact argument absorbs it.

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
This identity is an integer-polynomial identity only for the selected integer lifts of the ciphertext components. The input phase contract established earlier is, however, only a congruence modulo Q. In general, for the chosen component lifts one has
\\[
x_i:=c_{0,i}+c_{1,i}s=\\Delta m_i+e_i+Qz_i
\\]
for an integer polynomial z_i, not necessarily z_i=0. Consequently, the exact integer product x_1x_2 contains the additional terms
\\[
Qz_1(\\Delta m_2+e_2)+Qz_2(\\Delta m_1+e_1)+Q^2z_1z_2.
\\]
After multiplication by t/Q, these terms are multiples of t as integer polynomials, but they are not automatically zero in the integer phase before the final BFV decoding operation. They cannot simply be discarded from a coefficientwise nearest-rounding margin argument. A complete correctness proof must either establish a lift-compatibility condition that makes the relevant z_i zero for the actual component-product lift, or explicitly track the induced terms through componentwise scale-and-round, reduction modulo Q, and final decoding modulo t. The current recurrence does not yet do this. The exact Q/P coefficient reconstruction conditions alone do not establish z_i=0.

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
Using \\(Q=t\\Delta+r\\), simplify the exact expression algebraically:
\\[
\\boxed{\\eta=-\\frac{\\Delta r}{Q}m_{12}
+\\frac{t^2\\Delta^2}{Q}k.}
\\]
This identity retains both the floor-scale remainder and plaintext modular reduction. It must not be replaced by \\(\\eta=0\\) unless the relevant terms are proved to vanish.

A computable conservative bound follows from message bounds. Suppose
\\[
\\|m_i\\|_\\infty\\leq M_i,\\qquad
\\|m_{12}\\|_\\infty\\leq M_{12}.
\\]
The negacyclic product inequality gives
\\[
\\|m_1m_2\\|_\\infty\\leq NM_1M_2.
\\]
Since \\(tk=m_1m_2-m_{12}\\), it follows that
\\[
\\|k\\|_\\infty\\leq K:=
\\frac{NM_1M_2+M_{12}}{t}.
\\]
The right-hand side need not be integral; it is an upper bound for the integer quotient coefficients. Since \\(Q=t\\Delta+r\\), the quotient coefficient satisfies
\\[
\\frac{t^2\\Delta^2}{Q}
=Q-2r+\\frac{r^2}{Q}.
\\]
The integer term \\(Qk\\) vanishes in the phase modulo \\(Q\\). Thus the quotient contribution must be reduced before taking an absolute bound; its residual coefficient is \\(-2r+r^2/Q\\). Consequently,
\\[
\\boxed{E_\\eta\\leq
\\frac{\\Delta r}{Q}M_{12}
+\\left(2r-\\frac{r^2}{Q}\\right)K.}
\\]
This is a bound on the residual phase representative after removing the exact multiple \\(Qk\\), not a claim that the unreduced rational discrepancy is zero. For the full centered plaintext interval, choose \\(M_{12}\\) according to the explicitly declared even/odd-`t` representative convention (for the usual centered interval, \\(M_{12}\\leq\\lfloor t/2\\rfloor\\)). A tighter quotient bound may be substituted only after proof. In particular, when \\(r=0\\), the entire quotient contribution vanishes modulo \\(Q\\).

## 6. Componentwise scale-and-round and its error

The reference implementation currently scales each tensor component separately. For each \(j\in\{0,1,2\}\), write the exact integer relation
\[
\widehat d_j=\operatorname{round}(\alpha d_j)=\alpha d_j+\rho_j,
\]
where the rounding rule is specified (the current reference uses R(x)=floor(x+1/2), so exact ties are rounded toward positive infinity). For this nearest-integer rule,
\[
\|\rho_j\|_\infty\leq\frac12.
\]
This statement applies only when the same exact integer coefficient is scaled and rounded; an RNS approximate base-extension error must be added separately if introduced later.

After recombination with the secret, the rounding contribution is
\[
e_{\mathrm{round}}=\rho_0+\rho_1s+\rho_2s^2.
\]
Assume the same centered integer secret representative is used in the phase analysis and
\[
\|s\|_\infty\leq S.
\]
For negacyclic multiplication,
\[
\|fg\|_\infty\leq N\|f\|_\infty\|g\|_\infty,
\qquad
\|s^2\|_\infty\leq NS^2.
\]
Applying the first inequality to each product gives
\[
\|\rho_1s\|_\infty
\leq N\cdot\frac12\cdot S=\frac{NS}{2},
\]
and
\[
\|\rho_2s^2\|_\infty
\leq N\cdot\frac12\cdot(NS^2)=\frac{N^2S^2}{2}.
\]
Consequently,
\[
\boxed{
E_{\mathrm{round}}=
\|e_{\mathrm{round}}\|_\infty
\leq\frac12+\frac{NS}{2}+\frac{N^2S^2}{2}.
}
\]
This bound is conservative; cancellations may make the actual error smaller. It bounds the integer polynomial before reduction modulo Q. To use it in a decryption proof, the complete phase relation must be represented consistently modulo Q and the final decoding margin must prevent a modular wrap from invalidating the selected centered representative. The bound is not interchangeable with a single rounding of the already-decrypted phase.

## 7. Combined symbolic multiplication recurrence

The expression below is only a conditional algebraic ledger for the formal product of the selected phase lifts. It is not yet a correctness bound for the implemented ciphertext multiplication: the modular phase-lift terms z_i identified in Section 4 have not been propagated through componentwise scale-and-round and final decoding. Even if exact Q/P tensor reconstruction returns the intended centered integer tensor coefficients and no approximate base-extension error is present, those facts do not imply z_i=0. The displayed recurrence becomes applicable to the implementation only after a lift-compatibility proof or a rigorous bound for all induced lift terms has been supplied. Under that additional, currently unproved condition, the scaled phase error relative to \(\Delta m_{12}\) is bounded by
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
For a three-component tensor ciphertext whose only newly introduced error at this stage is componentwise scale-and-round, the rounding term must be included in the complete phase error. In particular, if \(E_{\mathrm{pre}}\) bounds all other phase-error contributions after scaling (including the multiplication cross-terms and \(E_\eta\)), a sufficient ledger is
\[
E_{\mathrm{final}}\leq E_{\mathrm{pre}}+
\frac12+\frac{NS}{2}+\frac{N^2S^2}{2},
\]
provided the exact Q/P reconstruction assumptions of Section 9 hold and the same centered secret representative is used throughout. The strict decoding condition then becomes
\[
t\left(E_{\mathrm{pre}}+
\frac12+\frac{NS}{2}+\frac{N^2S^2}{2}\right)+Mr<Q/2.
\]
For deeper circuits, propagate the resulting complete error bound through every subsequent operation rather than adding this term only once if further componentwise rounding occurs.

The implementation must verify the strict inequality for every supported circuit and every coefficient bound. Equality is not accepted. This criterion is a sufficient decoding condition under the stated convention; it is not a security estimate.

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

Before using the Rust margin helper as a BFV correctness criterion, derive and freeze the integer-lift relation for each input phase and propagate the resulting z_i terms through the exact componentwise scale-and-round and final decryption map. In parallel, freeze the exact plaintext representative/tie convention and define a computable bound for the quotient polynomial k over the supported message domain. The existing Rust helper validates only the arithmetic composition of supplied abstract bounds; it must not be presented as an end-to-end BFV correctness check until the lift-wrap obligation is resolved.

No speedup, constant-time, side-channel-resistance, or cryptographic-security claim follows from this specification.
