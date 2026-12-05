# Modular ring arithmetic design — pre-BFV implementation

## 1. Purpose and status

This document specifies the mathematical and software-interface requirements for modular polynomial arithmetic that will precede BFV implementation.

It is a design specification, not executable code and not a finalized cryptographic parameter set. It deliberately does not choose the ring degree, plaintext modulus, ciphertext modulus, modulus representation, or transform algorithm.

The implementation target remains software on general-purpose processors. This work is separate from the complementary RNS-BFV publication.

## 2. Keep the two moduli distinct

The design uses two different coefficient moduli:

- Plaintext modulus \(t\), defining \(R_t=\mathbb Z_t[X]/(X^N+1)\).
- Ciphertext modulus \(q\), defining \(R_q=\mathbb Z_q[X]/(X^N+1)\).

They have different roles and must be represented by distinct typed objects or otherwise be impossible to confuse at API boundaries.

Plaintext encoding and centered decoding operate with \(t\). Ciphertext components, public/secret-key relations, and ciphertext arithmetic operate with \(q\). BFV scaling and decryption connect these domains, but do not make their moduli interchangeable.

No routine should silently substitute \(t\) for \(q\), or vice versa.

## 3. Mathematical ring and canonical representation

For a positive integer modulus \(m\ge2\), define

\[
R_m=\mathbb Z_m[X]/(X^N+1).
\]

A ring element is represented by exactly \(N\) coefficients:

\[
a(X)=a_0+a_1X+\cdots+a_{N-1}X^{N-1}.
\]

The canonical coefficient representation is

\[
a_i\in\{0,1,\ldots,m-1\}.
\]

The vector length is part of the ring element's identity. Trailing zero coefficients must not be removed. Two operands can be combined only if they have the same dimension and the same modulus value and domain.

The coefficient order remains ascending degree order, consistent with the current integer-reference modules.

A signed integer \(v\) is mapped to its canonical residue modulo \(m\). Centered decoding is a separate operation: it maps a canonical residue to a chosen signed representative interval. Encoding and centered decoding must not be conflated with the underlying modular ring operations.

## 4. Required operations

The first modular arithmetic layer should expose only the following mathematical operations:

1. Construction from a modulus and a length-\(N\) coefficient vector, validating all inputs.
2. Coefficient-wise addition modulo \(m\).
3. Coefficient-wise subtraction modulo \(m\).
4. Negation modulo \(m\).
5. Negacyclic multiplication modulo \(m\).
6. Equality that checks both the modulus/domain and the complete coefficient vector.
7. Conversion from signed integer reference coefficients to canonical residues, with explicit modulus selection.

For addition and subtraction, every output coefficient is reduced to its canonical representative in \([0,m-1]\).

Negacyclic multiplication is defined by

\[
c_k=\sum_{i+j\equiv k\pmod N}
(-1)^{\lfloor(i+j)/N\rfloor}a_i b_j\pmod m.
\]

Equivalently, ordinary polynomial products are reduced using

\[
X^N=-1.
\]

The first modular multiplication implementation should be a simple, auditable reference convolution. It should prioritize correctness and transparent bounds over speed. An NTT or other optimized multiplication path is a later, separately validated implementation.

## 5. Arithmetic safety requirements

The implementation must never rely on wrapping machine-integer overflow as a substitute for reduction modulo \(m\).

Every intermediate operation must be safe under the selected backend's proven bounds. The eventual implementation strategy may use a sufficiently wide intermediate type, a carefully specified reduction routine, Montgomery arithmetic, Barrett-style reduction, or a multi-modulus representation. This document does not select among them.

In particular:

- The maximum modulus and coefficient width must be explicit in the implementation type.
- Multiplication must not form an overflowing machine-width product.
- Accumulation must not overflow before reduction.
- Subtraction must avoid unsigned underflow.
- Conversion between integer, canonical-residue, and centered representations must be explicit.
- Invalid moduli, malformed coefficient vectors, dimension mismatches, and incompatible modulus domains must return structured errors.
- No arithmetic API should silently reduce a value under a different modulus.

A future fixed-width backend must document a bound for every product and accumulator. If a proof depends on a bound such as \(a_i,b_i\in[0,m-1]\), that precondition must be enforced by construction or checked at the API boundary.

## 6. Negacyclic reference algorithm

For two length-\(N\) inputs, the correctness-first reference algorithm is:

1. Initialize \(N\) output accumulators to zero.
2. For every pair \((i,j)\), calculate the product of the two canonical input coefficients using a safe intermediate representation.
3. Let \(d=i+j\), \(k=d\bmod N\).
4. Add the product to accumulator \(k\) if \(\lfloor d/N\rfloor\) is even; subtract it if that quotient is odd.
5. Reduce each completed accumulator modulo \(m\) to its canonical representative.

For indices \(0\le i,j<N\), the degree \(d\) is at most \(2N-2\), so at most one negacyclic wrap occurs in this direct product. The sign rule is therefore especially simple in the first reference implementation.

The implementation must not confuse this modular convolution with the existing signed-integer reference convolution. The latter detects \(i128\) overflow and computes over integers; this layer computes in \(\mathbb Z_m\).

## 7. Separation from exact-integer semantics

The modular ring operations are correct in \(R_m\) regardless of whether their residues represent the intended ordinary integers.

For plaintext computations, exact signed-integer interpretation additionally requires the previously specified no-wrap condition. If all relevant intermediate coefficients have absolute value at most \(M\), a sufficient condition is

\[
2M<t.
\]

This condition applies to plaintext values and does not establish BFV ciphertext decryption correctness. Ciphertext noise and the BFV decryption inequality require a separate derivation for the selected BFV variant.

For ciphertext operations in \(R_q\), correctness is not established merely because each coefficient operation is correctly reduced modulo \(q\). The BFV scaling, decryption, and noise analysis must prove that the decrypted plaintext is the intended result.

## 8. Type and API design requirements

The eventual Rust API should make domain confusion difficult:

- A modulus value must be validated once and carried with the ring context.
- Plaintext-ring and ciphertext-ring contexts should be distinguishable at the type/API level, even if they share a lower-level arithmetic backend.
- A polynomial element should retain its dimension and ring context.
- Binary operations should reject operands with different dimensions or incompatible contexts.
- Constructors should accept signed integers or canonical residues through distinct, explicit entry points.
- Centered decoding should return signed values without mutating the canonical ring element.
- Error cases should use a dedicated error type rather than panics or silent truncation.

Names such as `PlaintextRing`, `CiphertextRing`, `PlaintextPolynomial`, and `CiphertextPolynomial` are provisional API concepts, not commitments to a particular Rust representation. The concrete generic/type design is open until the modulus backend and BFV variant are selected.

## 9. AsymRed integration boundary

The current AsymRed implementation has a narrow proven domain:

\[
q_A=2^w-\delta,\quad w\in\{54,55\},
\]

\[
1\le\delta\le2^{\lfloor w/2\rfloor}-1,
\quad 0\le z\le(q_A-1)^2.
\]

It must not be treated as a general modular-reduction backend.

Before any call site can use AsymRed, the design must establish:

1. The relevant modulus is exactly of the supported form.
2. The selected \(w\) and \(\delta\) satisfy the proven constraints.
3. The input to every reduction call lies in the proven interval.
4. All intermediate products and accumulations are representable.
5. The routine is appropriate for the intended plaintext or ciphertext arithmetic domain.
6. Its timing and side-channel properties are separately assessed; the current correctness tests do not certify constant-time behavior.

No AsymRed call site is introduced by this design document.

## 10. Validation plan for the future modular reference layer

Once a concrete safe backend is selected, tests should include:

- Modulus validation: reject \(m<2\).
- Canonical input validation or explicit normalization, according to the constructor contract.
- Zero, one, and additive-inverse identities.
- Addition/subtraction inverse identities.
- Multiplication by zero and one.
- Commutativity and distributivity over tested vectors.
- Negacyclic wrap checks, including \(X^{N-1}X=-1\).
- Differential comparison against an independent arbitrary-precision reference.
- Boundary residues \(0\), \(1\), and \(m-1\).
- Values near the maximum supported modulus and intermediate-product bounds.
- Rejection of mismatched dimensions and modulus contexts.
- Separate tests for signed encoding and centered decoding, including even and odd moduli.
- Property-based or deterministic randomized tests over multiple dimensions and moduli.

The arbitrary-precision oracle must be independent of the optimized/fixed-width implementation. If an external big-integer dependency is selected for testing, it must be declared explicitly and must not be confused with the production arithmetic backend.

## 11. Decisions intentionally left open

The following decisions are deferred until they can be justified together:

- Ring degree \(N\).
- Plaintext modulus \(t\).
- Ciphertext modulus \(q\).
- Single-modulus versus multi-modulus/RNS representation.
- Fixed-width versus arbitrary-precision reference backend.
- Production modular multiplication and reduction algorithms.
- Whether an NTT is used, and its exact modulus/root requirements.
- BFV variant, scaling convention, secret/error distributions, and ciphertext representation.
- Noise-growth and decryption-correctness bounds.
- Security target and security-estimation methodology.
- Whether and where AsymRed can be used under its proven input bounds.

No numerical modulus or cryptographic security claim follows from this document.

## 12. Scope guardrails

- BFV remains the primary scheme direction.
- BGV is only a possible later comparison; CKKS remains outside the initial scope.
- Preserve exact-integer semantics only where the plaintext no-wrap and BFV decryption-correctness conditions are both proved.
- Keep plaintext modulus \(t\) distinct from ciphertext modulus \(q\).
- Keep the implementation target to software on general-purpose processors.
- Do not add FPGA, ASIC, or dedicated-hardware work.
- Do not import parameters or assumptions from the complementary RNS-BFV paper.
- Do not claim a complete BFV/FHE implementation, security, constant-time behavior, or performance at this design stage.
