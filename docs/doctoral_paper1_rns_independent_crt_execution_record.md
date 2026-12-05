# Rust execution record: independent CRT differential validation

**Project:** Doctoral thesis Paper 1  
**Harness:** `tools/rust_playground/doctoral_paper1_rns_multiprecision_harness.rs`  
**Modules:** `src/big_uint32.rs` and `src/rns_multiprecision_base_extension.rs`  
**Execution environment:** Rust Playground  
**Execution date:** 2026-12-05  
**Test mode:** `Test`

## User-reported execution output

```text
running 19 tests
test big_uint32::tests::comparison_uses_length_then_high_limbs ... ok
test big_uint32::tests::multiplication_by_u64_crosses_multiple_limbs ... ok
test big_uint32::tests::division_by_two_propagates_high_bit ... ok
test big_uint32::tests::addition_propagates_carry_across_limbs ... ok
test big_uint32::tests::multiplication_by_zero_clears_value ... ok
test big_uint32::tests::remainder_handles_moduli_near_u64_max ... ok
test big_uint32::tests::subtraction_propagates_borrow_across_limbs ... ok
test big_uint32::tests::product_exceeds_u128_without_truncation ... ok
test big_uint32::tests::subtraction_rejects_underflow ... ok
test big_uint32::tests::zero_and_normalization ... ok
test rns_multiprecision_base_extension::tests::even_product_midpoint_maps_to_negative_half ... ok
test rns_multiprecision_base_extension::tests::exhaustive_small_centered_interval_matches_integer_oracle ... ok
test rns_multiprecision_base_extension::tests::rejects_non_coprime_source_basis ... ok
test rns_multiprecision_base_extension::tests::product_over_128_bits_and_negative_centered_value ... ok
test rns_multiprecision_base_extension::tests::rejects_invalid_target_modulus ... ok
test rns_multiprecision_base_extension::tests::large_basis_matches_independent_crt_golden_vectors ... ok
test rns_multiprecision_base_extension::tests::rejects_noncanonical_residue ... ok
test rns_multiprecision_base_extension::tests::rejects_wrong_residue_count ... ok
test rns_multiprecision_base_extension::tests::target_may_share_factor_with_source ... ok

test result: ok. 19 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Result

**PASS — 19/19 unit tests.**

The run includes the independent CRT golden-vector test using a 30-modulus source basis with a 155-bit product and target moduli 127, 131, and 137. The reported result confirms that the Rust implementation matched all four stored independent reference vectors.

## Scope and limitations

This validates the tested reference implementation and these particular test vectors. It does not establish BFV correctness, noise bounds, security, constant-time behavior, NTT integration, or performance. The golden-vector test is a finite differential check, not a proof for all possible inputs.
