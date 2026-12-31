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
The recurrence retains \(S\) symbolically for generality. For the candidate Paper 1 construction specified in `docs/bfv_encryption_generation_spec.md`, the coefficientwise ternary secret gives the deterministic support bound \(S=1\).

## 2. Ciphertext and decryption-phase convention

A two-component ciphertext is \(c=(c_0,c_1)\in R_Q^2\). Its decryption phase is
\[
v(c)=\operatorname{cent}_Q(c_0+c_1s).
\]
For a correctly formed encryption of plaintext representative \(m\in R_t\), the construction must establish, under the chosen lift and modulo convention, an integer-phase relation
\[
c_0+c_1s=\Delta m+e\pmod Q,
\]
where \(e\in R\) is the complete phase error. Define \(E=\|e\|_\infty\). This relation is the interface contract for this recurrence. The symbolic public-key and encryption equations, candidate sampling distributions, and initial error support are specified in `docs/bfv_encryption_generation_spec.md`. They are not yet a concrete parameter selection, a security analysis, or an implemented key-generation/encryption process.

For any supported ciphertext, the correctness analysis must bound the centered phase error relative to the intended scaled plaintext, not merely the size of individual ciphertext components.

## 3. Initial encryption and addition/subtraction

Let the initial encryption error obey \(\|e_{\mathrm{enc}}\|_\infty\leq E_{\mathrm{enc}}\), as derived from the specified symbolic encryption equations and candidate sampling supports. This document does not assign concrete parameter values.

For the public-key and encryption equations specified in
`docs/bfv_encryption_generation_spec.md`, the initial phase error is
\[
e_{\mathrm{enc}}=eu+e_1+e_2s.
\]
If the coefficientwise integer supports satisfy
\[
\|e\|_\infty\leq E_e,\quad
\|u\|_\infty\leq E_u,\quad
\|e_1\|_\infty\leq E_{e_1},\quad
\|e_2\|_\infty\leq E_{e_2},\quad
\|s\|_\infty\leq S,
\]
then the negacyclic product inequality gives the symbolic bound
\[
\boxed{
E_{\mathrm{enc}}
\leq
N E_e E_u+E_{e_1}+N E_{e_2}S.
}
\]
This is conditional on the stated coefficient supports and the selected
integer representatives. No numerical values or probability claims are
implied until the distributions and their supports are fixed.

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
\[
m_1\pm m_2=m_{\pm}+t\ell_{\pm},
\]
where \(\ell_{\pm}\) is the integer quotient polynomial. Since \(t\Delta=Q-r\), the phase relative to \(\Delta m_{\pm}\), modulo \(Q\), includes the deterministic correction \(-r\ell_{\pm}\). Thus a valid bound is
\[
E_{\pm}\leq E_1+E_2+rL_{\pm},\qquad
L_{\pm}\geq\|\ell_{\pm}\|_\infty.
\]
The quotient bound must be derived from the supported message domain. Omitting this term is justified only when the quotient is zero, \(r=0\), or a separate exact argument absorbs it.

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

For the current `encrypt_reference` interface, the input messages
\(m_1,m_2\) are canonical coefficient representatives in \([0,t)\).
The corresponding phase relations are
\[
v_1=\Delta m_1+\varepsilon_1,\qquad v_2=\Delta m_2+\varepsilon_2,
\]
with those canonical input representatives. The formal unscaled product is
\[
v_1v_2=\Delta^2m_1m_2+
\Delta(m_1\varepsilon_2+m_2\varepsilon_1)+\varepsilon_1\varepsilon_2.
\]
This identity is an integer-polynomial identity for the selected integer lifts of the ciphertext components. The input phase contract is only a congruence modulo Q. For the chosen centered component lifts, write
\[
x_i:=c_{0,i}+c_{1,i}s=A_i+Qz_i,\qquad
A_i:=\Delta m_i+\varepsilon_i,
\]
where \(z_i\in R\) is an integer polynomial and need not be zero. The
message bounds \(M_i\) in this input-phase decomposition must therefore
bound the canonical input domain; for the full interface domain use
\(M_i=t-1\). The centered output message representative is introduced
separately after plaintext multiplication. Then
\[
x_1x_2=A_1A_2+QZ,\qquad
Z=z_1A_2+z_2A_1+Qz_1z_2.
\]
The componentwise scale-and-round operation, followed by recombination with the secret, therefore has the exact integer-phase form
\[
\frac{t}{Q}x_1x_2+e_{\mathrm{round}}
=\frac{t}{Q}A_1A_2+tZ+e_{\mathrm{round}}.
\]
Although \(tZ\) is an integer polynomial, it is not generally zero modulo Q and can affect the subsequent BFV decryption map. It must not be discarded merely because it is a multiple of t.

A concrete exact counterexample is recorded in the Rust test
\texttt{records\_nonzero\_lift\_quotient\_counterexample\_to\_naive\_product\_claim}.
It uses \(Q=35,P=221,t=3,N=2,\Delta=11,s=-3\), with input component constants
\[
(c_{0,1},c_{1,1})=(-17,-2),\qquad
(c_{0,2},c_{1,2})=(-1,15).
\]
Both input phases are congruent to \(-11=\Delta(-1)\pmod {35}\), so both have zero phase error. Their lift quotients are \(z_1=0,z_2=-1\). The exact tensor is \((17,-253,-30)\), its componentwise rounded result is \((1,-22,-3)\), and decryption returns \(0\), whereas the expected plaintext product is \(1\pmod 3\). Thus the existing toy differential corpus does not establish general multiplication correctness.

The lift term can be bounded rather than assumed away. Suppose the centered coefficients of \(c_{0,i}\) and \(c_{1,i}\) obey bounds \(B_{0,i}\) and \(B_{1,i}\), respectively, and \(\|s\|_\infty\le S\). Since
\[
\|x_i\|_\infty\le B_{0,i}+NB_{1,i}S,\qquad
\|A_i\|_\infty\le\Delta M_i+E_i,
\]
an integer upper bound for the lift quotient is
\[
Z_i^{\max}:=
\left\lfloor
\frac{B_{0,i}+NB_{1,i}S+\Delta M_i+E_i}{Q}
\right\rfloor,\qquad
\|z_i\|_\infty\le Z_i^{\max}.
\]
Consequently, a sufficient coefficientwise bound for the additional scaled phase term is
\[
E_{\mathrm{lift}}\le
tN\left[
Z_1^{\max}(\Delta M_2+E_2)
+Z_2^{\max}(\Delta M_1+E_1)
+QZ_1^{\max}Z_2^{\max}
\right].
\]
This bound is conservative and depends on explicit bounds for the centered ciphertext components as well as the secret, messages, and input phase errors. A distribution-independent fallback is always available when the implementation uses coefficientwise centered representatives modulo Q: each component coefficient satisfies |c_{j,i}| <= floor(Q/2), so one may set B_{0,i}=B_{1,i}=floor(Q/2) for both inputs. The Rust helper `bfv_phase_lift_error_bound_for_centered_components` applies this fallback directly. It is valid without assuming a particular encryption distribution, but may be very loose. The symbolic encryption equations and candidate sampling supports do not, by themselves, justify tighter deterministic centered-component bounds. Such bounds require additional justified information about the ciphertext components. The repository contains deterministic reference key-generation and encryption functions that accept caller-supplied samples, as well as reference decryption, tensor, and scale-and-round arithmetic. These functions do not implement randomness or production sampling, and they do not constitute a complete BFV scheme.

The absence of a tighter deterministic bound can also be established
directly for the candidate support. The specified coefficientwise ternary
supports include the constant polynomials s=1 and u=1. Fix any admissible
values of the remaining samples and the plaintext. With s=u=1, the
generation equations become

\[
c_1=a+e_2\pmod Q,
\qquad
c_0=-a+e+e_1+\Delta m\pmod Q.
\]

As a ranges over R_Q, each expression separately ranges over all of R_Q.
Thus every centered residue can occur in each ciphertext component, and
no strictly smaller deterministic coefficient bound is valid for the
entire candidate support. This is a support argument, not a claim that
these cases are likely. It does not assert that c_0 and c_1 are independent
or that every pair of component values is jointly attainable.


### Distinct tensor-coefficient lift quotient

The phase-lift quotients \(z_i\) above are not the same objects as the
coefficientwise tensor-lift quotients introduced here. This distinction is
essential when comparing the exact QP integer-lift oracle with a modular
BFV scale-and-round operator.

Let \(D_j\in R\), for \(j\in\{0,1,2\}\), be the unreduced integer
coefficients of the tensor components formed from the selected centered
integer lifts of the four input ciphertext components:
\[
D_0=a_0b_0,\qquad
D_1=a_0b_1+a_1b_0,\qquad
D_2=a_1b_1.
\]
For each coefficient, let \(\widehat D_j\) be the centered representative
of the corresponding residue modulo \(Q\), using the fixed centered
interval
\[
\mathcal I_Q=
[-\lfloor Q/2\rfloor,\ \lceil Q/2\rceil-1].
\]
There is a unique integer polynomial \(h_j\) satisfying
\[
\boxed{D_j=\widehat D_j+Qh_j.}
\]
The polynomial \(h_j\) records the quotient discarded when the unreduced
tensor coefficient is reduced modulo \(Q\) and centered. It is not an
input-phase quotient \(z_i\), and no identity permits one to substitute
one for the other.

For coefficientwise bounds
\[
\|a_0\|_\infty\le A_0,\quad
\|a_1\|_\infty\le A_1,\quad
\|b_0\|_\infty\le B_0,\quad
\|b_1\|_\infty\le B_1,
\]
the negacyclic product inequality gives
\[
T_0=NA_0B_0,\qquad
T_1=N(A_0B_1+A_1B_0),\qquad
T_2=NA_1B_1,
\]
with \(\|D_j\|_\infty\le T_j\). Set \(C_Q=\lfloor Q/2\rfloor\).
Since \(\|\widehat D_j\|_\infty\le C_Q\), a valid integer bound is
\[
\boxed{
H_j=\left\lfloor\frac{T_j+C_Q}{Q}\right\rfloor,
\qquad
\|h_j\|_\infty\le H_j.
}
\]
These bounds require valid bounds on the actual centered input
coefficients. If no tighter bounds are justified, the universal choice
\(A_0=A_1=B_0=B_1=C_Q\) is available, but may be too conservative to
certify a useful decoding margin.

Let \(R(x)=\lfloor x+1/2\rfloor\), with ties toward \(+\infty\). Integer
translation equivariance gives, coefficientwise,
\[
R\!\left(\frac{tD_j}{Q}\right)
-
R\!\left(\frac{t\widehat D_j}{Q}\right)
=
R\!\left(\frac{t\widehat D_j}{Q}+th_j\right)
-
R\!\left(\frac{t\widehat D_j}{Q}\right)
=th_j.
\]
Thus the QP integer-lift and centered-modular scale-and-round outputs
differ in component \(j\), modulo \(Q\), by \(th_j\). After recombination
with the same secret polynomial, their decryption phases differ by
\[
\boxed{
\Delta\phi
=t(h_0+h_1s+h_2s^2)\pmod Q.
}
\]
For \(\|s\|_\infty\le S\), a sufficient coefficientwise bound before
reduction modulo \(Q\) is
\[
\boxed{
E_h\le
t\left(H_0+NH_1S+N^2H_2S^2\right).
}
\]
This is a bound on the discrepancy between two operators, not an
additional rounding error inside either operator. In particular:

- The QP integer-lift operator rounds the unreduced \(D_j\).
- The modular operator first reduces \(D_j\) modulo \(Q\), selects
  \(\widehat D_j\), and rounds that centered representative.
- They are interchangeable only if their output difference is proved
  harmless for the exact supported decryption and decoding conditions.
  A sufficient proof may establish equality modulo \(Q\), or may include
  the discrepancy in a complete strict decoding-margin argument.
- If the modular operator is the specified BFV multiplication semantics,
  replacing it with the QP integer-lift result without this proof changes
  the ciphertext operation. The exactness of QP reconstruction alone
  does not establish equivalence to modular BFV multiplication.

The bound \(E_h\) must not be silently identified with, or added twice to,
the input phase-lift contribution \(E_{\mathrm{lift}}\) arising from
\(z_i\). They quantify different decompositions and answer different
questions. For a QP-path correctness analysis, account for the \(z_i\)
term in the QP phase recurrence. For a modular-path analysis obtained by
translating a QP-path ledger, include the exact operator correction
\(-t(h_0+h_1s+h_2s^2)\) (or a valid bound such as \(E_h\)) once. If the
modular path is analyzed directly, derive its phase recurrence directly
rather than treating \(E_h\) as an intrinsic error of that path.

### Direct centered-modular phase recurrence

For the normative BFV modular operator, first reduce each tensor
coefficient modulo Q and select its centered representative
\widehat D_j in \mathcal I_Q. Then apply componentwise scale-and-round:
\[
Y_j=R\!\left(\frac{t\widehat D_j}{Q}\right),
\qquad j\in\{0,1,2\},
\]
with ties toward positive infinity. The output components are
represented modulo Q. For phase analysis, use the integer representatives
Y_j before final modular reduction and define
\[
U=\widehat D_0+\widehat D_1s+\widehat D_2s^2.
\]
Since the tensor is formed in \(R_Q\), and the input phase
congruences are \(x_i=A_i+Qz_i\) with
\(A_i=\Delta m_i+\varepsilon_i\), where \(m_i\) are the canonical
input representatives supplied to `encrypt_reference`, there is an
integer polynomial g such that
\[
\boxed{U=A_1A_2+Qg.}
\]
This is an identity in the integer polynomial ring after choosing the
specified centered representatives; g need not be zero.

For each coefficient, write
\[
Y_j=\frac{t\widehat D_j}{Q}+\rho_j,
\qquad |\rho_j|\leq\frac12.
\]
Recombining with the same integer secret representative gives
\[
\begin{aligned}
\phi_{\mathrm{out}}
&=Y_0+Y_1s+Y_2s^2\\
&=\frac{t}{Q}U+
  \rho_0+\rho_1s+\rho_2s^2\\
&=\frac{t}{Q}A_1A_2+tg+
  \rho_0+\rho_1s+\rho_2s^2.
\end{aligned}
\]
Thus the input phase-lift quotients z_i and tensor-coefficient
quotients h_j are absorbed into the single quotient g for this direct
modular-path decomposition. Do not add E_lift or E_h separately to
this modular recurrence.

A sufficient bound for g follows from the centered interval and the
negacyclic product inequality. Put
\[
C_Q=\lfloor Q/2\rfloor.
\]
Because \(\|\widehat D_j\|_\infty\leq C_Q\),
\[
\|U\|_\infty
\leq C_Q(1+NS+N^2S^2).
\]
Also,
\[
\|A_1A_2\|_\infty
\leq N(\Delta M_1+E_1)(\Delta M_2+E_2).
\]
Since \(Qg=U-A_1A_2\), the following integer bound is valid:
\[
\boxed{
G=\left\lfloor
\frac{
C_Q(1+NS+N^2S^2)
+N(\Delta M_1+E_1)(\Delta M_2+E_2)
}{Q}
\right\rfloor,
\qquad \|g\|_\infty\leq G.
}
\]
The interval \(\mathcal I_Q=[-\lfloor Q/2\rfloor,
\lceil Q/2\rceil-1]\) has maximum absolute value
\(\lfloor Q/2\rfloor\) for even and odd Q, so this C_Q is
valid under the representative convention in Section 1.

Expanding the input phase product gives
\[
E_{\mathrm{cross}}
=\frac{t}{Q}
\left[N\Delta(M_1E_2+M_2E_1)+NE_1E_2\right].
\]
Using the plaintext-product/floor-scale discrepancy from Section 5,
the quotient bound above, and the componentwise rounding bound from
Section 6, a sufficient direct modular-path recurrence relative to
\(\Delta m_{12}\) is
\[
\boxed{
E_{\mathrm{mul,mod}}
\leq E_{\mathrm{cross}}
+E_{\delta_{\mathrm{scale}}}
+tG+E_{\mathrm{round}}.
\]
Here \(E_{\mathrm{round}}\leq
\tfrac12(1+NS+N^2S^2)\). These are bounds on the pre-reduction
integer phase decomposition; the final correctness claim still
requires the strict decoding margin in Section 8.

This direct modular recurrence is distinct from the QP integer-lift
recurrence. It uses the single quotient g and must not also add
E_lift or E_h. All message, phase-error, secret, and centered
representative hypotheses used in these bounds must hold for the
supported inputs.

### Five-component phase-lift bound

A tensor product of two three-component ciphertexts has five raw
components. When such a five-component ciphertext is used as an input
to a subsequent multiplication, its decryption phase is represented by
the degree-four polynomial
\[
x_i=c_{0,i}+c_{1,i}s+c_{2,i}s^2+c_{3,i}s^3+c_{4,i}s^4.
\]
Write its integer phase decomposition as
\[
x_i=\Delta m_i+\varepsilon_i+Qz_i,
\]
where \(m_i\) is the selected centered plaintext representative and
\(\varepsilon_i\) is the input phase error.

Suppose the centered coefficients of component \(c_{j,i}\) have
absolute bound \(B_{j,i}\), for \(j\in\{0,1,2,3,4\}\), and
\(\|s\|_\infty\leq S\). By repeated negacyclic-product coefficient
bounds,
\[
\|x_i\|_\infty\leq
B_{0,i}+NB_{1,i}S+N^2B_{2,i}S^2
+N^3B_{3,i}S^3+N^4B_{4,i}S^4.
\]
Consequently, an integer upper bound for the lift quotient is
\[
Z_i^{\max}:=
\left\lfloor
\frac{
B_{0,i}+NB_{1,i}S+N^2B_{2,i}S^2
+N^3B_{3,i}S^3+N^4B_{4,i}S^4
+\Delta M_i+E_i
}{Q}
\right\rfloor,
\qquad
\|z_i\|_\infty\leq Z_i^{\max}.
\]

For two such inputs, the same exact phase decomposition gives
\[
x_1x_2
=(\Delta m_1+\varepsilon_1)
 (\Delta m_2+\varepsilon_2)
+Q\bigl[z_1(\Delta m_2+\varepsilon_2)
+z_2(\Delta m_1+\varepsilon_1)+Qz_1z_2\bigr].
\]
Thus a sufficient coefficientwise bound for the additional scaled
phase contribution is
\[
E_{\mathrm{lift}}\leq
tN\left[
Z_1^{\max}(\Delta M_2+E_2)
+Z_2^{\max}(\Delta M_1+E_1)
+QZ_1^{\max}Z_2^{\max}
\right].
\]

The Rust helper
`bfv_phase_lift_error_bound_for_five_component_ciphertexts`
implements this bound using five component bounds for each input.
Its inputs must be valid coefficientwise bounds for the actual
centered components, together with valid bounds for the secret,
centered messages, and input phase errors. The helper bounds only
the phase-lift contribution; it does not establish the correctness
of a complete multiplication pipeline.

This case is distinct from the three-component-input bound above.
It does not implement relinearization, key switching, or a
five-by-five tensor multiplication (which would produce nine raw
components). It therefore does not certify arbitrary-depth evaluation
or a complete leveled BFV scheme.

If \(\|m_i\|_\infty\leq M_i\) and \(\|\varepsilon_i\|_\infty\leq E_i\), a conservative coefficient bound for the non-message part before scale is
\[
E_{\mathrm{prod,unscaled}}
\leq N\Delta(M_1E_2+M_2E_1)+NE_1E_2.
\]
This is a bound on the phase cross-terms in the unscaled integer product, not yet the final BFV decryption-noise bound.

## 5. Exact plaintext-product lift and floor-scale discrepancy

For the current `encrypt_reference` interface, let \(m_1,m_2\) be the canonical input plaintext representatives, coefficientwise in \([0,t)\). Do not center these input representatives before multiplying them by \(\Delta\). Let \(m_{12}\) be the selected centered representative of their polynomial product modulo \(t\), and define the integer polynomial quotient \(k\) coefficientwise by
\[
m_1m_2=m_{12}+tk.
\]
The quotient depends on the exact polynomial multiplication and the chosen centered representative; it must be computed or bounded for the declared plaintext domain.

Set \(\alpha=t/Q\). The deterministic discrepancy between the scaled message product and the desired scaled plaintext is
\[
\delta_{\mathrm{scale}}=\alpha\Delta^2m_1m_2-\Delta m_{12}.
\]
Using \(Q=t\Delta+r\), simplify the exact expression algebraically:
\[
\boxed{\delta_{\mathrm{scale}}=-\frac{\Delta r}{Q}m_{12}
+\frac{t^2\Delta^2}{Q}k.}
\]
This identity retains both the floor-scale remainder and plaintext modular reduction. It must not be replaced by \(\delta_{\mathrm{scale}}=0\) unless the relevant terms are proved to vanish.

A computable conservative bound follows from message bounds. Suppose
\[
\|m_i\|_\infty\leq M_i,\qquad
\|m_{12}\|_\infty\leq M_{12}.
\]
For canonical input coefficients, the full-domain choice is
\(M_i=t-1\). For the centered output representative,
\(M_{12}=\lfloor t/2\rfloor\) is valid.
The negacyclic product inequality gives
\[
\|m_1m_2\|_\infty\leq NM_1M_2.
\]
Since \(tk=m_1m_2-m_{12}\), the coefficientwise quotient satisfies
\[
\|k\|_\infty\leq
\frac{NM_1M_2+M_{12}}{t}.
\]
Define
\[
K_{\mathrm{num}}=NM_1M_2+M_{12},
\qquad
K_{\mathrm{int}}=
\left\lfloor\frac{K_{\mathrm{num}}}{t}\right\rfloor.
\]
Because every coefficient of \(k\) is an integer, the preceding real-valued bound implies the sharper integral bound
\[
\boxed{\|k\|_\infty\leq K_{\mathrm{int}}.}
\]
This integer refinement is valid for the declared centered plaintext representatives and does not require an additional assumption about the quotient.

Since \(Q=t\Delta+r\), the quotient coefficient satisfies
\[
\frac{t^2\Delta^2}{Q}
=Q-2r+\frac{r^2}{Q}.
\]
The integer term \(Qk\) vanishes in the phase modulo \(Q\). Thus the quotient contribution must be reduced before taking an absolute bound; its residual coefficient is \(-2r+r^2/Q\). Consequently,
\[
\boxed{E_{\delta_{\mathrm{scale}}}\leq
\frac{\Delta r}{Q}M_{12}
+\left(2r-\frac{r^2}{Q}\right)K_{\mathrm{int}}.}
\]
The centered plaintext interval is \(\mathcal I_t=[-\lfloor t/2\rfloor,\lceil t/2\rceil-1]\). For even \(t\), the midpoint residue is represented by \(-t/2\). For this interval, \(M_{12}\leq\lfloor t/2\rfloor\). In particular, when \(r=0\), the entire quotient contribution vanishes modulo \(Q\).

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

## 7. Combined symbolic multiplication recurrences

The document distinguishes two operators and therefore maintains two
separate correctness ledgers.

### QP integer-lift path

For the QP integer-lift operator, the phase ledger after tensor
multiplication and componentwise scale-and-round is
\[
E_{\mathrm{mul,QP}}
\leq E_{\mathrm{cross}}
+E_{\delta_{\mathrm{scale}}}
+E_{\mathrm{lift}}+E_{\mathrm{round}}.
\]
Here \(E_{\mathrm{lift}}\) bounds the additional phase term
generated by the input phase quotients \(z_i\) in Section 4.
Its explicit sufficient bound depends on centered component bounds,
the secret bound, and the input message/error bounds. If those
component bounds cannot be established for the supported
ciphertext-generation process, the QP recurrence cannot be instantiated.
If approximate base extension is used, add its separately proven
phase-domain contribution.

### Direct centered-modular path

For the normative BFV modular operator, use the direct recurrence
derived in Section 4:
\[
\boxed{
E_{\mathrm{mul,mod}}
\leq E_{\mathrm{cross}}
+E_{\delta_{\mathrm{scale}}}
+tG+E_{\mathrm{round}}.
\]
The quotient g and its sufficient bound G are defined in Section 4.
This ledger absorbs the input phase-lift and tensor-centering effects
in one exact identity. It must not also include E_lift or E_h.
The executable QP margin helper described in Section 8 does not
evaluate this modular recurrence.

The quantity E_h in Section 4 bounds the difference between the QP
integer-lift operator and the centered-modular operator. It is an
operator-discrepancy bound, not an intrinsic error term to add to
either direct ledger. If a modular-path bound is instead obtained by
translating a QP ledger, the exact signed correction
\(-t(h_0+h_1s+h_2s^2)\) must be included once, using signed
analysis or a conservative bound such as E_h. The direct modular
recurrence above avoids that translation.

Both recurrences are symbolic sufficient bounds. A valid instantiation
must state the message bounds, error bounds, secret bound, centered
component/representative bounds, quotient bound for k, and exact Q/P
range hypotheses where applicable. If the scale-and-round algorithm
or selected multiplication operator changes, the relevant recurrence
must be re-derived.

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
For the executable margin evaluation, distinguish the base
pre-rounding contribution from the complete pre-rounding error.
Define

\[
E_{\mathrm{cross}}
=
\frac{t}{Q}
\left[N\Delta(M_1E_2+M_2E_1)+NE_1E_2\right],
\qquad
E_{\mathrm{base}}
=
E_{\mathrm{cross}}+E_{\delta_{\mathrm{scale}}},
\qquad
E_{\mathrm{pre}}
=
E_{\mathrm{base}}+E_{\mathrm{lift}}.
\]

The Rust field `pre_rounding_error_bound` reports the conservative
integer bound for \(E_{\mathrm{base}}\), while
`phase_lift_error_bound` reports \(E_{\mathrm{lift}}\).
Their sum, reported as `combined_pre_rounding_error_bound`,
bounds \(E_{\mathrm{pre}}\).

These executable fields account for the input phase-lift term associated
with \\(z_i\\) on the QP integer-lift path. They do not include the
operator-discrepancy bound \\(E_h\\), nor do they evaluate the direct
modular quotient \\(g\\) or its bound \\(G\\). The helper's reported
margin is therefore a QP-path margin, not a certificate for the
centered-modular operator. Use the separate modular recurrence above
for a modular-path certificate.

The complete error bound is therefore

\[
E_{\mathrm{final}}\leq E_{\mathrm{pre}}+
\frac12+\frac{NS}{2}+\frac{N^2S^2}{2}.
\]

For the direct centered-modular path, define
\[
E_{\mathrm{pre,mod}}
=E_{\mathrm{cross}}+E_{\delta_{\mathrm{scale}}}+tG.
\]
Its complete sufficient bound, including componentwise rounding, is
\[
\boxed{
E_{\mathrm{final,mod}}
\leq E_{\mathrm{pre,mod}}
+\frac12+\frac{NS}{2}+\frac{N^2S^2}{2}.
}
\]
The corresponding strict decoding condition is
\[
tE_{\mathrm{final,mod}}+Mr<Q/2.
\]
This is a mathematical modular-path recurrence, not a result reported
by the current Rust QP margin helper.

Provided the exact Q/P reconstruction assumptions of Section 9 hold,
the centered plaintext representative convention is fixed, the quotient
bound for \(k\) in the plaintext product is valid over the supported
message domain, all message, input-error, secret, and centered
ciphertext-component bounds used to instantiate \(E_{\mathrm{pre}}\)
have been established, and the same centered secret representative is
used throughout, the strict decoding condition becomes

\[
t\left(E_{\mathrm{pre}}+
\frac12+\frac{NS}{2}+\frac{N^2S^2}{2}\right)+Mr<Q/2.
\]
For deeper circuits, propagate the resulting complete error bound through every subsequent operation rather than adding this term only once if further componentwise rounding occurs.


### Circuit-level propagation contract

The recurrence is applied node by node to the supported ciphertext circuit.
Each ciphertext entering an operation must carry valid bounds for its
centered plaintext representative and its complete phase error. Bounds
must describe the actual output of the preceding operation, under the
same representative and modulo conventions.

- **Fresh encryption:** use \(E_{\mathrm{enc}}\) only for a newly generated
  ciphertext satisfying the encryption-generation assumptions and
  coefficient-support bounds in
  `docs/bfv_encryption_generation_spec.md`.
- **Addition or subtraction:** propagate the two input phase-error bounds
  using \(E_{\pm}\leq E_1+E_2\). If the plaintext result is reduced to its
  centered representative, include the corresponding \(rL_{\pm}\) term.
  The output message bound must also be established for that result.
- **Multiplication:** use the complete output error bound, including
  pre-rounding, phase-lift, and componentwise-rounding contributions.
  The output message bound must describe the centered product modulo \(t\).
  Any later multiplication also requires valid centered ciphertext-component
  bounds for this output; input component bounds must not be reused without
  justification.
- **Subsequent operations:** pass each node's resulting message and phase-error
  bounds to its successor. Recompute or conservatively propagate all
  additional bounds required by that operation, including centered component
  bounds where phase-lift analysis requires them.

The Rust helpers evaluate individual bounds and margins; they do not maintain
a circuit ledger, establish the provenance of caller-supplied bounds, or
automatically produce the next ciphertext's complete bound record. The caller
must maintain this node-by-node ledger. Where a helper accepts only integer
bounds, any fractional upper bound, including the rounding contribution,
must be converted using a conservative ceiling before it is supplied as an
input to a later operation. The initial encryption bound must never be reused
as the error bound of a ciphertext that has undergone homomorphic operations.


The implementation must verify the strict inequality for every supported circuit and every coefficient bound. Equality is not accepted. This criterion is a sufficient decoding condition under the stated convention; it is not a security estimate.

### Executable conservative margin evaluation

The Rust helper `bfv_multiplication_margin_with_centered_components` composes the pre-rounding multiplication bound with the distribution-independent centered-component phase-lift bound, then adds the doubled componentwise-rounding bound and checks the strict decoding inequality using integer arithmetic. Its report exposes the separate pre-rounding, phase-lift, combined, and doubled-margin values so that a rejected margin can be audited.

Because the universal component bound permits every centered residue modulo Q, the resulting phase-lift term can dominate the margin. A failed check means only that this conservative sufficient bound does not certify the supplied symbolic instance; it does not prove that a concrete encryption instance necessarily decrypts incorrectly. Conversely, a passing result is conditional on all hypotheses in this document, especially exact component reconstruction and valid message/error bounds. The helper does not replace the symbolic encryption-generation specification with an implemented key-generation and encryption process, nor does it establish security.

### Executable direct centered-modular margin evaluation

The Rust helper `bfv_modular_tensor_quotient_bound` evaluates the
distribution-independent quotient bound
\[
G=
\left\lfloor
\frac{
\lfloor Q/2\rfloor(1+NS+N^2S^2)
+N(\Delta M_1+E_1)(\Delta M_2+E_2)
}{Q}
\right\rfloor.
\]
The helper `bfv_modular_multiplication_margin` then combines
`bfv_multiplication_pre_rounding_error_bound` (the integer ceiling for
\(E_{\mathrm{cross}}+E_{\delta_{\mathrm{scale}}}\)) with \(tG\),
adds the exact doubled componentwise-rounding bound, and evaluates the
strict doubled decoding inequality. Its report exposes \(G\), \(tG\),
the combined pre-rounding bound, and both sides of the inequality.

This is a separate direct-modular ledger. It does not call or reuse
`bfv_phase_lift_error_bound_for_centered_components`, and it does not
add \(E_{\mathrm{lift}}\) or \(E_h\). The QP margin helper remains
specific to the QP integer-lift recurrence. A successful modular report is
conditional on the caller-supplied message, phase-error, secret, and
centered-representative assumptions, as well as the exact modular
scale-and-round semantics. It is not an end-to-end BFV implementation or
a cryptographic-security proof.

## 9. RNS and implementation obligations

The symbolic recurrence assumes exact integer semantics. The implementation must separately establish:
- the Q and P bases and all pairwise-coprimality/range conditions;
- exact centered Q-to-P lifting of each ciphertext component;
- exact tensor coefficient reconstruction in QP;
- exact scale-and-round semantics and the output residues modulo Q;
- no unaccounted wraparound at any intermediate stage;
- checked arithmetic or arbitrary precision for every bound calculation.

The current Q/P toy reference and componentwise scale-and-round tests validate only their stated test domains. They do not validate arbitrary parameter sets or approximate RNS base extension.

### Condiciones suficientes para la reconstrucción exacta Q/P

Sea \(Q=\prod_i q_i\), \(P=\prod_j p_j\), y sea \(N\) la dimensión del anillo. Para cada coeficiente del tensor negacíclico se utiliza la cota conservadora

\[
|d_k|\le \frac{NQ^2}{2}.
\]

La reconstrucción centrada desde la base combinada QP es única bajo la condición suficiente

\[
P>NQ,
\]

pues entonces \(QP>NQ^2\), y el intervalo centrado de reconstrucción contiene todos los coeficientes acotados anteriores.

Para garantizar además que el resultado redondeado de \(td_k/Q\) tenga un representante centrado único en P, la implementación exige la condición suficiente adicional

\[
P>tNQ+1.
\]

Para \(t\ge2\), esta segunda condición implica la primera. Ambas condiciones se comprueban explícitamente en `exact_bfv_scale_round_component`. Son contratos suficientes de rango para esta implementación de referencia, no requisitos matemáticos universales de todo algoritmo posible de escalado y redondeo.

El escalado reconstruye exactamente cada coeficiente entero desde QP, aplica redondeo al entero más cercano con empates hacia \(+\infty\), y devuelve el resultado módulo cada primo de Q.

## 10. Explicit exclusions and next implementation gate

### Consistencia entre las bases Q y P

La función integrada `exact_qp_ciphertext_tensor_product` construye los residuos de P mediante extensión exacta de los representantes centrados de los coeficientes de Q. A continuación calcula el tensor en ambas bases a partir de esos mismos representantes enteros. Por construcción, los residuos correspondientes en Q y P representan el mismo coeficiente entero del tensor.

En cambio, `exact_scale_round_tensor_components` también admite estructuras `TensorComponents` construidas manualmente. En ese caso, no puede verificar por sí sola que los residuos de ambas bases tengan un origen entero común. La consistencia Q/P y las cotas de los coeficientes son precondiciones del llamador. La composición integrada `exact_qp_tensor_product_and_scale_round` satisface la condición de origen común mediante su construcción.


This recurrence does not yet include key-switching/relinearization error, deferred-relinearization schedules, bootstrapping, a concrete encryption distribution, an RLWE security estimate, or a final parameter set. Those remain separate obligations.

The integer-lift relation for each input phase and the resulting \(z_i\) contribution are explicitly derived and bounded in Section 4. Section 4 also distinguishes the tensor-coefficient quotients \(h_j\), which quantify the exact discrepancy between the QP integer-lift and centered-modular scale-and-round operators. The Rust helper provides a distribution-independent fallback for the \(z_i\) phase-lift bound based on centered ciphertext-component representatives modulo \(Q\); no corresponding automated \(h_j\) discrepancy ledger is implied by that helper. These derivations do not establish that the conservative component bounds are tight or representative of a particular encryption distribution.

The next implementation gate is to specify the supported ciphertext-generation process and prove the component bounds \(B_{0,i},B_{1,i}\) for that process, or deliberately retain the universal centered-residue fallback and account for its conservatism. In parallel, freeze the supported plaintext representative convention and provide a computable bound for the quotient polynomial \(k\) over the supported message domain. The exact \(Q/P\) reconstruction and range hypotheses in Section 9 must also hold for every supported parameter set.

The Rust margin helper composes the supplied abstract bounds and checks the resulting sufficient inequality. It is not an end-to-end BFV correctness check until the encryption-generation assumptions, component bounds, plaintext-domain bounds, and exact implementation obligations have all been established.

No speedup, constant-time, side-channel-resistance, or cryptographic-security claim follows from this specification.
