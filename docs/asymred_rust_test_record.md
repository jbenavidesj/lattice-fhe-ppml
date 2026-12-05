# AsymRed Rust test execution record

## Result

The Rust unit-test suite was executed successfully in the Rust Playground.

- Execution environment: Rust Playground (browser-based Rust compiler)
- Playground profile: Test
- Optimization profile: Release
- Source file: `asymred.rs`
- Source revision tested: `278b0e20bd8deafcfbfeb3daf97597f241557369`
- Test result: **5 passed, 0 failed, 0 ignored**
- Test execution time reported by the runner: **0.02 s**
- Additional non-test harness: **0 tests**, successful

## Test output

```text
running 5 tests
test tests::boundaries_and_neighbours ... ok
test tests::maximum_delta_and_upper_input_boundary ... ok
test tests::parameter_identity_and_domain_are_checked ... ok
test tests::rejects_delta_outside_proof_bound ... ok
test tests::deterministic_randomized_reference_comparison ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Scope and limitations

This is an actual Rust test execution in Rust Playground. It is not a native build on the researcher's local machine and it is not a GitHub Actions run. The exact Rust compiler version and a shareable Playground permalink were not recorded with the supplied output.

The result confirms that the five listed unit tests pass for the tested source revision. It does not establish FHE security, constant-time execution, side-channel resistance, or performance on a target processor. The test result should not be described as a full validation of the FHE construction.
