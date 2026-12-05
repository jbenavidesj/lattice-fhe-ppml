# Rust execution record: 32-bit-limb multiprecision arithmetic

**Project:** Doctoral thesis Paper 1  
**Module:** `src/big_uint32.rs`  
**Execution environment:** Rust Playground  
**Execution date:** 2026-12-05  
**Test mode:** `Test`

## Result

```text
running 10 tests
test tests::addition_propagates_carry_across_limbs ... ok
test tests::division_by_two_propagates_high_bit ... ok
test tests::multiplication_by_u64_crosses_multiple_limbs ... ok
test tests::comparison_uses_length_then_high_limbs ... ok
test tests::multiplication_by_zero_clears_value ... ok
test tests::product_exceeds_u128_without_truncation ... ok
test tests::subtraction_propagates_borrow_across_limbs ... ok
test tests::zero_and_normalization ... ok
test tests::remainder_handles_moduli_near_u64_max ... ok
test tests::subtraction_rejects_underflow ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## What this execution establishes

The ten unit tests passed for the implemented reference operations:
- canonical zero representation and limb normalization;
- magnitude comparison;
- addition with carry propagation;
- subtraction with borrow propagation and underflow rejection;
- multiplication by a 64-bit word, including zero;
- division by two with cross-limb bit propagation;
- remainder by a nonzero 64-bit modulus;
- exact construction of a product whose width exceeds 128 bits.

## Scope and limitations

This execution validates only the unit tests in `big_uint32.rs`. It does not establish correctness of the complete RNS base-extension algorithm, BFV correctness/noise bounds, cryptographic security, constant-time behavior, or performance. Those require separate specifications and executions.

**Status:** PASS — 10/10 unit tests.
