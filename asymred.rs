//! Scalar reference implementation of AsymRed for w = 54 or 55.
//!
//! The unchecked kernel assumes the invariants documented in docs/asymred_proof.md.
//! It is a correctness reference, not a constant-time certification.

/// Canonical reduction of z modulo q using q = 2^w - delta.
///
/// Returns None if the public parameters or input interval are invalid.
pub fn asym_red(z: u128, q: u64, delta: u64, w: u32) -> Option<u64> {
    if !(w == 54 || w == 55) || q == 0 || delta == 0 {
        return None;
    }
    // The two-fold reduction proof requires delta <= 2^(floor(w/2)) - 1.
    // Reject out-of-proof parameters before evaluating the modulus identity.
    let delta_max = (1u64 << (w / 2)) - 1;
    if delta > delta_max {
        return None;
    }
    let b = 1u128 << w;
    if q as u128 != b - delta as u128 {
        return None;
    }
    if z > (q as u128 - 1) * (q as u128 - 1) {
        return None;
    }
    Some(asym_red_unchecked(z, q, delta, w))
}

/// Hot scalar kernel. Preconditions:
/// - w is 54 or 55;
/// - q = 2^w - delta and 1 <= delta <= 2^(floor(w/2))-1;
/// - 0 <= z <= (q-1)^2.
///
/// The result is in [0,q-1] and congruent to z modulo q.
#[inline]
fn asym_red_unchecked(z: u128, q: u64, delta: u64, w: u32) -> u64 {
    let mask_w = (1u128 << w) - 1;
    let z_h = z >> w;
    let z_l = z & mask_w;

    let t1 = z_h * delta as u128 + z_l;
    let t1_h = t1 >> w;
    let t1_l = t1 & mask_w;

    let t2 = (t1_h * delta as u128 + t1_l) as u64;

    // The proof establishes t2 < 2q < 2^56, so both casts and this
    // signed subtraction are representable for w in {54,55}.
    let d = (t2 as i64) - (q as i64);
    let negative_mask = (d >> 63) as u64; // all ones iff t2 < q
    t2 - (q & !negative_mask)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODULI: [(u32, u64, u64); 4] = [
        (55, 36_028_797_002_170_369, 16_793_599),
        (55, 36_028_796_951_838_721, 67_125_247),
        (54, 18_014_398_508_400_641, 1_081_343),
        (54, 18_014_398_507_892_737, 1_589_247),
    ];

    fn splitmix64(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    #[test]
    fn parameter_identity_and_domain_are_checked() {
        let (_, q, delta) = MODULI[0];
        assert!(asym_red(0, q, delta, 55).is_some());
        assert!(asym_red((q as u128).pow(2), q, delta, 55).is_none());
        assert!(asym_red(0, q, delta + 1, 55).is_none());
        assert!(asym_red(0, q, delta, 53).is_none());
    }

    #[test]
    fn rejects_delta_outside_proof_bound() {
        let w = 54;
        let delta = 1u64 << 28;
        let q = (1u64 << w) - delta;
        let z = (q as u128 - 1) * (q as u128 - 1);
        assert!(asym_red(z, q, delta, w).is_none());
    }

    #[test]
    fn maximum_delta_and_upper_input_boundary() {
        for w in [54u32, 55u32] {
            let delta = (1u64 << (w / 2)) - 1;
            let q = (1u64 << w) - delta;
            let max_z = (q as u128 - 1) * (q as u128 - 1);
            let got = asym_red(max_z, q, delta, w).unwrap();
            assert_eq!(got as u128, max_z % q as u128);
            assert!(got < q);
        }
    }

    #[test]
    fn boundaries_and_neighbours() {
        for &(w, q, delta) in &MODULI {
            let q128 = q as u128;
            let max_z = (q128 - 1) * (q128 - 1);
            let mut values = vec![0, 1, q128 - 1, q128, q128 + 1, max_z];
            for j in 0..=16u128 {
                for base in [q128, 2 * q128, 3 * q128, (1u128 << w), (1u128 << (2 * w))] {
                    for z in [base.saturating_sub(j), base + j] {
                        if z <= max_z {
                            values.push(z);
                        }
                    }
                }
            }
            for z in values {
                let got = asym_red(z, q, delta, w).unwrap();
                assert_eq!(got as u128, z % q128, "w={w}, q={q}, z={z}");
                assert!(got < q);
            }
        }
    }

    #[test]
    fn deterministic_randomized_reference_comparison() {
        for &(w, q, delta) in &MODULI {
            let max_z = (q as u128 - 1) * (q as u128 - 1);
            let mut seed = q ^ ((w as u64) << 56) ^ delta;
            for _ in 0..100_000 {
                let hi = splitmix64(&mut seed) as u128;
                let lo = splitmix64(&mut seed) as u128;
                let z = ((hi << 64) | lo) % (max_z + 1);
                let got = asym_red(z, q, delta, w).unwrap();
                assert_eq!(got as u128, z % q as u128, "w={w}, q={q}, z={z}");
            }
        }
    }
}
