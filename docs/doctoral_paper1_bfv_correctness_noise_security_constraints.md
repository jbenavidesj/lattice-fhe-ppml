# Doctoral Paper 1 — BFV correctness, noise, and security constraints

## Exclusive identity and scope

This document belongs exclusively to the doctoral thesis Paper 1:

**An Ultra-Efficient Lattice-Based Fully Homomorphic Encryption Scheme for Resource-Constrained Hardware Architectures**

It is not part of the separate complementary publication and imports no parameters, measurements, or claims from it. The implementation target remains software on general-purpose processors. FPGA, ASIC, and dedicated hardware are outside scope.

This is a mathematical constraint specification. It does not claim that a complete RNS-BFV scheme, security estimate, multiplication path, or lazy-relinearization implementation has already been validated.

## 1. Parameter roles must remain distinct

The eventual construction must distinguish:

- (N): polynomial ring dimension, with ciphertext ring based on (X^N+1);
- (t): plaintext modulus;
- (Q=prod_i q_i): ciphertext modulus represented by pairwise-coprime RNS limbs;
- (chi_s): secret distribution;
- (chi_e): error distribution;
- circuit/profile parameters: supported depth, multiplication count, and message bounds.

No numerical value is selected here. A candidate is not acceptable merely because its limbs are NTT-friendly or fit a machine word.

## 2. BFV decryption correctness: a conservative sufficient condition

For a BFV variant using the scale
[
Delta=lfloor Q/tfloor,qquad Q=tDelta+r,quad 0le r<t,
]
write a decrypted phase coefficient, before reduction modulo (Q), as
[
v=Delta m+e,
]
where (m) is the chosen centered plaintext representative and (e) is the complete decryption error/noise coefficient under the exact convention of the construction.

Let
[
|m|le M,qquad |e|le E.
]
A sufficient coefficientwise condition for nearest-integer decoding to recover (m) is
[
tE+Mr < Q/2.
]
For the full centered plaintext interval, one may take (M=lfloor t/2floor), subject to the chosen even-(t) tie convention. A stricter margin should be retained in implementation and experiments; equality is not accepted.

This inequality follows from
[
left|rac{t}{Q}v-might|
le rac{t|e|+|m|r}{Q}<rac12.
]
It is a sufficient bound for this stated scale-and-round convention, not a complete BFV proof for every variant. The actual construction must specify polynomial norm, coefficientwise versus infinity-norm bounds, centered representatives, modular wrap handling, and decoding tie rules.

For polynomial decryption, the bound must hold for every coefficient after all supported operations. A bound on the initial encryption error alone is insufficient.

## 3. Noise accounting must follow the actual operations

The analysis must derive bounds for the exact chosen secret/error distributions and implementation convention. At minimum, separately account for:

1. encryption error and public-key error contribution;
2. ciphertext addition and subtraction;
3. ciphertext-plaintext multiplication, if supported;
4. ciphertext-ciphertext tensor multiplication;
5. scale-and-round / modulus or basis conversion;
6. key switching and relinearization;
7. any deferred relinearization interval and the final decryption phase.

The paper must define one consistent norm and prove each transition. Do not add informal scalar estimates from incompatible norms. For negacyclic polynomial multiplication, include the dimension-dependent convolution growth or a tighter proven bound for the selected norm.

For each supported circuit, propagate a conservative bound (E_{mathrm{final}}) and verify
[
tE_{mathrm{final}}+M r<Q/2.
]
Also report the remaining correctness margin
[
mu=Q/2-(tE_{mathrm{final}}+Mr),
]
which must be strictly positive. The margin is a mathematical correctness quantity, not a security estimate.

## 4. Multiplication and RNS scale-and-round

Ciphertext-ciphertext multiplication first produces a tensor ciphertext with additional components. Its correctness analysis must track the unscaled phase and all error cross-terms before applying the exact BFV scale-and-round procedure.

The RNS implementation must be compared coefficientwise against an arbitrary-precision reference for the same explicitly defined BFV variant. Exact CRT reconstruction, approximate base extension, and BFV scale-and-round are different operations and must not be conflated.

Before an optimized base conversion is used in the correctness path, specify:
- source and destination bases;
- input coefficient range;
- exact or approximate semantics;
- quotient/correction information;
- a proven worst-case error bound;
- how its contribution enters (E_{mathrm{final}}).

Until that proof exists, the implementation must use an exact reference path for correctness validation.

## 5. Lazy relinearization: algebraic and noise obligations

For a degree-two tensor ciphertext, the implementation must preserve the full component representation until relinearization. Deferring relinearization is not permission to discard components or treat the ciphertext as a two-component ciphertext prematurely.

The proof and tests must establish:

1. immediate and deferred paths decrypt to the same plaintext for the supported operation sequence;
2. component ordering and ring conventions are identical;
3. the deferred path's phase/noise is derived before key switching;
4. key-switching error is included at the point where relinearization actually occurs;
5. memory growth and component-count growth are bounded by the declared circuit schedule;
6. every intermediate and final coefficient remains within the proven arithmetic ranges.

Any claimed runtime benefit must be measured separately from correctness. No speedup is implied by the algebraic equivalence.

## 6. RLWE security assessment

Security assessment must use the exact final parameter set and document:

- ring dimension (N) and ciphertext modulus (Q);
- the full factorization / RNS limb structure of (Q);
- secret and error distributions, including support, variance, and sampling method;
- the exact RLWE variant and assumptions;
- estimator tool and version, input file, date, and reproducible output;
- classical and quantum cost models and attack families considered;
- the target security level and margin.

The analysis must not infer security from the bit length of (Q) alone. It must not treat NTT compatibility, AsymRed eligibility, or successful correctness tests as evidence of RLWE security. Parameter selection is provisional until the estimator has evaluated the exact distribution and modulus structure. Any estimator limitations must be stated.

## 7. AsymRed remains a per-limb arithmetic optimization

For each RNS limb, the AsymRed proof obligations remain independent of BFV correctness and RLWE security:

- exact supported modulus form (q_i=2^w-delta), (win{54,55});
- the proven delta range;
- the call-site operand bound (0le zle(q_i-1)^2);
- canonical exact output;
- safe machine-word intermediates;
- compatibility with the chosen NTT representation and multiplication pipeline.

AsymRed does not reduce the BFV noise bound. Its use cannot compensate for an insufficient decryption margin. A limb that fails any condition must use conventional exact modular reduction.

## 8. Candidate acceptance gates

A candidate RNS/BFV configuration must pass all applicable gates, in this order:

**Gate A — arithmetic basis**
- limb moduli are valid and pairwise coprime;
- (Q) is computed exactly;
- all residues and CRT conventions are consistent.

**Gate B — transform compatibility**
- every NTT limb is a suitable prime field;
- (2Nmid(q_i-1));
- an element of exact order (2N) is found and verified;
- transform and inverse-transform normalization are tested.

**Gate C — BFV correctness**
- encryption/decryption conventions are fully specified;
- noise bounds are derived for the supported circuit;
- RNS multiplication and scale-and-round match the exact reference;
- the final strict decoding inequality and positive margin hold.

**Gate D — RLWE security**
- exact distributions and modulus structure are evaluated;
- classical and quantum estimates meet the stated target with a justified margin.

**Gate E — optimization admissibility**
- AsymRed is independently admissible per limb and call site;
- lazy relinearization has an algebraic equivalence proof and a bounded schedule;
- optimizations are compared by controlled ablation without changing other parameters.

Failure at a gate rejects or revises the candidate; it must not be hidden by a performance result.

## 9. Evidence boundary and next task

Passing the existing CRT/NTT screening tests does not pass Gates C or D. No final (N), (t), (q_i), (Q), secret distribution, or security level is selected in this document.

The next technical task is to formalize the exact BFV variant and its norm conventions, then derive operation-by-operation noise recurrences for the declared circuit profile. Only after that should candidate parameter sets be generated and sent to a lattice estimator. No GitHub Actions execution is required for this specification work.
