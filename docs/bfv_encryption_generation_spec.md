# Doctoral Paper 1 — BFV key-generation and encryption-generation specification

## 1. Purpose, status, and scope

This document records the candidate key-generation and encryption-generation
distributions and equations used to instantiate the initial encryption-error
term in `docs/doctoral_paper1_bfv_noise_recurrence.md`.

It belongs exclusively to doctoral Paper 1. It is a mathematical sampling
specification, not an implementation, a security proof, a final parameter
set, or a proof of end-to-end BFV correctness. The parameter \(\eta\), ring
degree \(N\), plaintext modulus \(t\), and total ciphertext modulus \(Q\)
remain symbolic.

The implementation target remains software on general-purpose processors.
This document does not introduce FPGA, ASIC, or dedicated-hardware scope and
does not import parameters or claims from the separate complementary
RNS-BFV publication.

## 2. Ring and modulus conventions

Let
\[
R=\mathbb Z[X]/(X^N+1),\qquad
R_Q=R/QR,\qquad R_t=R/tR.
\]

The total ciphertext modulus is \(Q\). If an RNS representation is used,
\[
Q=\prod_{i=0}^{L-1}q_i,
\]
where each limb modulus satisfies \(q_i\geq2\), and the limb moduli are pairwise coprime. Thus \(q_i\)
denotes an individual RNS modulus and never the total ciphertext modulus.

Let
\[
Q=t\Delta+r,\qquad
\Delta=\left\lfloor\frac Qt\right\rfloor,\qquad
0\le r<t.
\]
The plaintext is \(m\in R_t\), represented coefficientwise using the centered interval
\[
\mathcal I_t=
\left[-\left\lfloor\frac t2\right\rfloor,
\left\lceil\frac t2\right\rceil-1\right].
\]
For even \(t\), the midpoint residue is represented by \(-t/2\). This is the plaintext representative convention used by the encoding and decoding analysis.

All polynomial products are negacyclic, with \(X^N=-1\). The coefficient
infinity norm is
\[
\|f\|_\infty=\max_{0\le j<N}|f_j|.
\]
For integer representatives, the conservative product inequality is
\[
\|fg\|_\infty\le N\|f\|_\infty\|g\|_\infty.
\]

## 3. Sampling distributions

All coefficient samples below are independent across polynomial
coefficients. Distinct polynomial samples are mutually independent unless
they are the same explicitly reused secret or public-key value.

### 3.1 Ternary secret and encryption randomness

The secret polynomial \(s\in R\) and fresh encryption-randomness polynomial
\(u\in R\) are sampled coefficientwise from
\[
\Pr[x=-1]=\Pr[x=0]=\Pr[x=1]=\frac13.
\]
The coefficients are independent. This is an ordinary coefficientwise
ternary distribution, not a fixed-Hamming-weight or sparse-ternary
distribution.

Consequently,
\[
\|s\|_\infty\le S=1,\qquad
\|u\|_\infty\le E_u=1.
\]
These are deterministic support bounds. They do not by themselves establish
security or suitability for any concrete parameter set.

### 3.2 Centered-binomial errors

For an integer parameter \(\eta\ge1\), define a coefficient sample
\[
X,Y\overset{\mathrm{ind}}{\sim}\operatorname{Binomial}(\eta,1/2),
\qquad Z=X-Y.
\]
The centered-binomial distribution \(\mathrm{CBD}_{\eta}\) is the
distribution of \(Z\). It has
\[
-\eta\le Z\le\eta,\qquad
\mathbb E[Z]=0,\qquad
\operatorname{Var}(Z)=\frac{\eta}{2}.
\]

The key-generation error \(e\) and fresh encryption errors \(e_1,e_2\)
are sampled independently, coefficientwise, from
\(\mathrm{CBD}_{\eta}\). Hence
\[
\|e\|_\infty\le E_e=\eta,\qquad
\|e_1\|_\infty\le E_{e_1}=\eta,\qquad
\|e_2\|_\infty\le E_{e_2}=\eta.
\]
These support bounds hold for every output of the specified sampler.
They are not tail bounds and require no probabilistic failure event.

The parameter \(\eta\) is not numerically selected here. A concrete
implementation must specify its sampler, entropy source, unbiasedness
requirements, and test strategy.

### 3.3 Uniform public polynomial

Sample \(a\) uniformly from \(R_Q\). Equivalently, each coefficient is
uniform in \(\mathbb Z_Q\).

For an RNS representation with pairwise-coprime \(q_i\), this distribution
can be sampled by choosing each residue independently and uniformly in
\(\mathbb Z_{q_i}\), coefficient by coefficient, and applying the CRT
isomorphism. The product of independent uniform limb residues is uniform
in \(\mathbb Z_Q\). This equivalence concerns distribution only; it does
not replace exact CRT reconstruction requirements.

A production implementation must use a cryptographically secure randomness
source. Deterministic samples are reserved for reproducible tests.

## 4. Key generation

Sample \(s\) and \(e\) as specified above, and sample \(a\) uniformly from
\(R_Q\). Define
\[
b=-as+e\pmod Q.
\]
The public and secret keys are
\[
pk=(b,a),\qquad sk=s.
\]
The corresponding public-key relation is
\[
b+as=e\pmod Q.
\]

The public-key component order is \((b,a)\), and the sign convention is
fixed as written. A change of sign or component order requires changing
the encryption and decryption equations consistently.

## 5. Encryption

For a plaintext \(m\in R_t\), sample a fresh \(u\) from the ternary
distribution and fresh independent \(e_1,e_2\) from
\(\mathrm{CBD}_{\eta}\). Using the public-key order \((b,a)\), compute
\[
c_0=bu+e_1+\Delta m\pmod Q,
\]
\[
c_1=au+e_2\pmod Q.
\]
The ciphertext is
\[
c=(c_0,c_1)\in R_Q^2.
\]

The plaintext coefficients supplied to `encrypt_reference` are canonical
representatives in \([0,t)\), and these exact integers are multiplied by
\(\Delta\). They are not first converted to the centered interval
\(\mathcal I_t\). The modular ciphertext outputs are represented
canonically by the implementation; centered lifts are selected later for
decryption phases and tensor coefficients. Any analysis that uses centered
plaintext representatives must explicitly account for the change of lift
from the canonical input representative.

## 6. Initial decryption phase and encryption error

Using the secret key \(s\), the decryption phase is
\[
\begin{aligned}
v
&=c_0+c_1s\\
&=bu+e_1+\Delta m+(au+e_2)s\\
&=\Delta m+eu+e_1+e_2s
\pmod Q,
\end{aligned}
\]
where the cancellation follows from \(b=-as+e\) and commutativity of
polynomial multiplication in \(R\).

Define the integer encryption-phase error polynomial
\[
e_{\mathrm{enc}}=eu+e_1+e_2s.
\]
The phase relation is therefore
\[
c_0+c_1s=\Delta m+e_{\mathrm{enc}}\pmod Q,
\]
where (m) is the canonical input representative supplied to
`encrypt_reference`, coefficientwise in \([0,t)\).

This is a modular phase identity. It does not assert that the centered
representative of the ciphertext phase equals the displayed integer
polynomial without an additional multiple-of-\(Q\) lift term. The
phase-lift contribution is handled separately in the multiplication
recurrence and must not be silently discarded.

## 7. Deterministic coefficientwise support bound

For negacyclic multiplication of integer representatives,
\[
\|fg\|_\infty\le N\|f\|_\infty\|g\|_\infty.
\]
Consequently,
\[
\begin{aligned}
\|e_{\mathrm{enc}}\|_\infty
&\le \|eu\|_\infty+\|e_1\|_\infty+\|e_2s\|_\infty\\
&\le NE_eE_u+E_{e_1}+NE_{e_2}S.
\end{aligned}
\]
Define
\[
\boxed{
E_{\mathrm{enc}}
=NE_eE_u+E_{e_1}+NE_{e_2}S.
}
\]
Under the supports fixed in Section 3,
\[
E_e=E_{e_1}=E_{e_2}=\eta,\qquad E_u=S=1,
\]
so
\[
\boxed{E_{\mathrm{enc}}\le(2N+1)\eta.}
\]

This is a deterministic worst-case support bound for the stated integer
polynomial expression. It is conservative; it does not use cancellation,
coefficient independence, or a probabilistic tail estimate. It is not a
claim that every coefficient attains the bound.

The recurrence document may use this value as its initial
\(E_{\mathrm{enc}}\), subject to the exact integer-representative and
phase-lift hypotheses stated there.

## 8. What this specification does not prove

The sampling rules, modular phase identity, and deterministic support bound
establish a candidate sufficient initial decryption condition, provided
that the centered phase representative satisfies the exact integer-lift
assumptions stated in the recurrence document. Those assumptions must be
verified for the concrete encoding and decryption procedure. In
particular, with \(M=\lfloor t/2\rfloor\) for the full
centered plaintext interval, the initial decryption condition is
\[
tE_{\mathrm{enc}}+rM<Q/2,
\qquad r=Q\bmod t.
\]
For the candidate supports, \(E_{\mathrm{enc}}\le(2N+1)\eta\).

This symbolic condition does not establish that a concrete parameter set
satisfies the margin. The remaining correctness obligations are:

1. instantiate and verify the strict initial decryption inequality for
   the selected concrete parameters;
2. establish plaintext no-wrap bounds for the intended integer
   computation;
3. account for phase-lift and component-reconstruction terms introduced
   by homomorphic operations;
4. prove the error contributions of addition, tensor multiplication,
   scale-and-round, and any supported relinearization;
5. propagate the complete error bound and verify the strict final
   decryption margin for every supported circuit.

The uniformity of \(a\) means no small centered coefficient bound for
\(a\), \(b\), or the ciphertext components is asserted here. Any tighter
component bound used in a phase-lift analysis requires a separate proof.
The distribution-independent centered-residue fallback remains valid
where its hypotheses apply.

No security level, RLWE estimator result, concrete parameter choice,
constant-time property, fault resistance, complete FHE functionality, or
end-to-end encryption implementation is claimed.

## 9. Implementation and review obligations

Before production implementation, the project must separately specify and
validate:

- cryptographically secure and unbiased sampling for every distribution;
- domain separation and independence of fresh samples;
- canonical encoding and serialization of keys and ciphertexts;
- exact CRT sampling/reconstruction behavior for the selected RNS basis;
- the centered-lift and rounding conventions shared by code, tests, and
  proofs;
- concrete \(N,Q,t,\eta\) choices supported by correctness and security
  analyses;
- end-to-end key-generation, encryption, decryption, and homomorphic tests.

This document fixes symbolic candidate distributions and their support
bounds only. It does not authorize adding encryption or key-generation
code before the remaining mathematical and parameter gates are reviewed.
