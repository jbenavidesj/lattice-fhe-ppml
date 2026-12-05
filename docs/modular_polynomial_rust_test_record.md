# Modular polynomial Rust Playground test record

## Status

**Result: PASS — 11 tests passed, 0 failed.**

The test output was supplied by the researcher after running the complete `modular_polynomial.rs` source in Rust Playground with the **Test** configuration.

## Reported output

```text
running 11 tests
test tests::multiplication_by_zero_and_one ... ok
test tests::addition_and_subtraction_are_canonical ... ok
test tests::multiplication_is_commutative_for_test_vectors ... ok
test tests::negacyclic_product_matches_hand_computed_reference ... ok
test tests::negation_is_additive_inverse ... ok
test tests::rejects_invalid_modulus_and_empty_polynomial ... ok
test tests::supports_products_near_u64_modulus_limit ... ok
test tests::rejects_dimension_modulus_and_domain_mismatches ... ok
test tests::rejects_noncanonical_residues ... ok
test tests::signed_encoding_and_centered_decoding_are_explicit ... ok
test tests::x_to_n_equals_minus_one ... ok

test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The second test target reported zero tests. It does not change the result of the first target: all 11 unit tests in the modular polynomial module passed.

## Coverage represented by the tests

The reported tests cover:

1. Rejection of invalid moduli and empty polynomial vectors.
2. Rejection of noncanonical residues.
3. Explicit signed encoding and centered decoding, including an even modulus midpoint.
4. Canonical modular addition and subtraction.
5. Modular negation and additive inverses.
6. A hand-computed negacyclic multiplication reference.
7. The identity \(X^N=-1\) at the negacyclic boundary.
8. Multiplication by zero and one.
9. Rejection of dimension, modulus, and semantic-domain mismatches.
10. Multiplication with residues near the maximum supported \(u64\) modulus.
11. Commutativity on deterministic test vectors.

## Scope and limitations

This is a Rust Playground test run of the module source. The compiler version and a permanent Playground permalink were not included in the supplied output.

The result supports the tested behavior of this correctness-first modular arithmetic module. It does **not** establish:

- successful compilation of the repository as a Cargo package via `cargo test`;
- a complete BFV or FHE construction;
- BFV encryption/decryption correctness or ciphertext-noise bounds;
- cryptographic security;
- constant-time execution or side-channel resistance;
- NTT compatibility or performance.

No GitHub Actions workflow was run for this validation.
