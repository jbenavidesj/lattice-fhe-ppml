A sufficient worst-case condition for the (QP) tensor representation to preserve the centered integer tensor coefficients is (P>NQ), assuming every input ciphertext coefficient is represented in the centered interval of magnitude at most (Q/2). Each coefficient of (d_0) or (d_2) is bounded by (NQ^2/4), while each coefficient of (d_1), a sum of two negacyclic products, is bounded by (NQ^2/2). Thus (QP>NQ^2) prevents wraparound of every tensor coefficient in the centered interval of the extended modulus.

There is a second, distinct range requirement after scaling. Since
[
|widehat d_{j,k}|
le rac{t}{Q}rac{NQ^2}{2}+rac12
=rac{tNQ}{2}+rac12,
]
a sufficient condition for the scaled coefficients to be uniquely represented in the centered interval modulo (P), before switching the result from basis (P) back to basis (Q), is
[
P>tNQ+1.
]
This stronger condition implies the first one for (tge2). Both bounds are deliberately conservative and assume centered input coefficients bounded by (Q/2); a tighter implementation-specific bound may be used only after proof. These inequalities are range conditions for this simple exact-lift model, not a parameter recommendation and not a substitute for analyzing the basis-extension algorithm's own correction/error behavior.

The standard RNS multiplication literature uses an auxiliary basis (P), tensoring in the extended basis (QP), scaling down by (Q) into basis (P), and switching the scaled result back to basis (Q). See Kim, Polyakov, and Zucca, [Revisiting Homomorphic Encryption Schemes for Finite Fields](https://opencryptology.org/2021/204/versions/20210919T071811Z.pdf), Algorithm 1. The precise RNS basis-extension and scaling implementation must still prove that it recovers the intended centered lifts; ordinary approximate base extension can introduce a multiple-of-(Q) overflow that must be corrected or included in the error analysis.

The auxiliary modulus (P) is not the BFV ciphertext modulus (Q), not the plaintext modulus (t), and not a new security parameter chosen independently: it is an implementation extension used to realize the exact scale-and-round operation. Its factorization into auxiliary RNS limbs and its NTT properties remain open.
