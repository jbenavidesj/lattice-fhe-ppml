# BFV Decryption Correctness: Scaling, Rounding, and a Sufficient Bound

## Status and scope

This document establishes a coefficient-wise sufficient condition for correct BFV decryption under the scale-and-round decoding convention. It is a mathematical design note, not an implementation or a security proof. No concrete values for the ring degree, plaintext modulus, ciphertext modulus, error distribution, or security level are selected here.

We work in
\[
R_q=\mathbb Z_q[X]/(X^N+1),\qquad
R_t=\mathbb Z_t[X]/(X^N+1),
\]
with integers \(N\ge 1\) and moduli \(q>t\ge 2\).

## 1. Message representatives and scale

For each plaintext coefficient in \(\mathbb Z_t\), choose its centered integer representative. For definiteness, use the interval
\[
I_t=\{-\lfloor t/2\rfloor,\ldots,\lceil t/2\rceil-1\}.
\]
Thus every centered coefficient \(m_i\) satisfies
\[
|m_i|\le M_t:=\lfloor t/2\rfloor.
\]

Define
\[
\Delta=\left\lfloor\frac qt\right\rfloor,\qquad
r=q-t\Delta,\qquad 0\le r<t.
\]
The scaled plaintext is \(\Delta m\) in \(R_q\). The remainder \(r\) must not be silently discarded: it contributes a deterministic decoding error.

## 2. Decryption relation

Let the ciphertext be \((c_0,c_1)\in R_q^2\), and let \(s\in R_q\) be the secret key. Suppose its decryption expression satisfies
\[
c_0+c_1s=\Delta m+e\pmod q,
\]
where \(e\in R_q\) is the complete decryption-noise polynomial for this ciphertext.

For each coefficient, take the centered integer lift of \(c_0+c_1s\) modulo \(q\). Denote it by \(v_i\). There is an integer \(k_i\) such that
\[
v_i=\Delta m_i+e_i-k_iq.
\]
The scale-and-round decoder is applied coefficient-wise:
\[
\widehat m_i=
\left\lfloor\frac{t v_i}{q}\right\rceil\pmod t,
\]
where \(\lfloor\cdot\rceil\) denotes rounding to the nearest integer. A tie-breaking convention may be fixed arbitrarily because the correctness condition below is strict and excludes ties.

Substituting \(q=t\Delta+r\) gives
\[
\frac{t v_i}{q}
=m_i-k_it+\frac{t e_i-rm_i}{q}.
\]
Therefore the decoder returns \(m_i-k_it\), and hence \(m_i\bmod t\), whenever
\[
|t e_i-rm_i|<\frac q2.
\]

## 3. Sufficient coefficient-wise correctness condition

Let
\[
\|e\|_\infty=\max_i|e_i|,\qquad
\|m\|_\infty=\max_i|m_i|.
\]
A sufficient condition for exact recovery of every plaintext coefficient is
\[
t\|e\|_\infty+r\|m\|_\infty<\frac q2.
\]
Using the centered-message bound, a message-independent sufficient condition is
\[
\boxed{\quad tE+r\lfloor t/2\rfloor<q/2\quad}
\]
whenever \(\|e\|_\infty\le E\).

The strict inequality matters: it keeps every scaled coefficient strictly inside the nearest-integer decoding interval. This bound explicitly accounts for both the complete decryption noise and the floor remainder in \(\Delta\).

A coarser bound, using only \(r<t\), is
\[
tE+(t-1)\lfloor t/2\rfloor<q/2.
\]
It is more conservative and should not replace the sharper expression when the actual remainder \(r\) is known.

## 4. Interpretation and limits

1. The bound is coefficient-wise in the negacyclic polynomial ring. The noise polynomial must already include the effects of ring multiplication, key error, encryption error, and any other terms present in the decryption relation.
2. A bound on a sampled error polynomial alone is not automatically a bound on the complete decryption noise \(e\).
3. This establishes correctness of the stated scale-and-round decoding relation under the bound. It does not establish IND-CPA security, RLWE hardness, parameter security, constant-time behavior, or implementation correctness.
4. The condition is for the basic ciphertext decryption relation. Homomorphic addition, multiplication, key switching, and relinearization change the noise and require their own derivations.
5. No assumption that \(q\) is prime, NTT-friendly, or of a particular bit length is made here. Those are separate parameter and implementation decisions.
6. The centered representative convention for plaintext coefficients must be kept consistent throughout encoding, bounds, tests, and decoding.

## 5. Obligations before implementation

Before implementing BFV key generation or encryption, the project must specify and prove:

- the exact secret-key and error distributions;
- the public-key relation and its sign convention;
- the encryption equations and the resulting complete decryption-noise expression;
- a bound (or justified failure probability) for that complete noise;
- compatibility of the chosen parameter set with the correctness inequality;
- a security analysis for the resulting RLWE-based construction.

Only after these obligations are resolved should concrete parameters be selected. The exact-integer reference layer and generic modular-polynomial layer remain separate from this BFV correctness argument.
