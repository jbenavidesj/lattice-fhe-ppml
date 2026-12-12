use std::hint::black_box;
use std::time::Instant;

use lattice_fhe_ppml::bfv_tensor_scale_round::exact_qp_tensor_product_and_scale_round;
use lattice_fhe_ppml::rns_multiprecision_base_extension::exact_centered_base_extend_multiprecision;
use lattice_fhe_ppml::rns_negacyclic_tensor::rns_negacyclic_tensor_product;

fn limb_inputs(n: usize, moduli: &[u64], seed: u64) -> (Vec<Vec<u64>>, Vec<Vec<u64>>) {
    let mut lhs = Vec::new();
    let mut rhs = Vec::new();

    for (limb, &q) in moduli.iter().enumerate() {
        let a = (0..n)
            .map(|i| (seed + (i as u64 + 1) * 17 + limb as u64 * 31) % q)
            .collect();
        let b = (0..n)
            .map(|i| (seed + (i as u64 + 3) * 29 + limb as u64 * 43) % q)
            .collect();
        lhs.push(a);
        rhs.push(b);
    }
    (lhs, rhs)
}

fn encode_small_polynomial(n: usize, moduli: &[u64], seed: u64) -> Vec<Vec<u64>> {
    moduli
        .iter()
        .map(|&q| {
            (0..n)
                .map(|i| {
                    let x = ((seed + i as u64 * 7) % 11) as i64 - 5;
                    x.rem_euclid(q as i64) as u64
                })
                .collect()
        })
        .collect()
}

fn measure<F: FnMut()>(label: &str, iterations: usize, mut f: F) {
    for _ in 0..10 {
        f();
    }

    let start = Instant::now();
    for _ in 0..iterations {
        f();
    }
    let elapsed = start.elapsed();
    let us = elapsed.as_secs_f64() * 1_000_000.0 / iterations as f64;

    println!(
        "{label}: {us:.3} us/op ({iterations} iterations, {:.3} ms total)",
        elapsed.as_secs_f64() * 1_000.0
    );
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn product(values: &[u64]) -> u128 {
    values.iter().fold(1u128, |acc, &x| acc * x as u128)
}

fn main() {
    println!("Paper 1 — reference arithmetic benchmarks");
    println!("Release mode; deterministic inputs; warm-up: 10 iterations");
    println!("Not a complete BFV implementation or a constant-time benchmark.");

    let rns_moduli = [65521u64, 65519u64];

    for n in [2usize, 4, 8, 16, 32] {
        let (lhs, rhs) = limb_inputs(n, &rns_moduli, 17);
        let iterations = (20_000usize / (n * n)).max(20);

        measure(&format!("rns_tensor N={n}, limbs=2"), iterations, || {
            black_box(
                rns_negacyclic_tensor_product(
                    black_box(&lhs),
                    black_box(&rhs),
                    black_box(&rns_moduli),
                )
                .unwrap(),
            );
        });
    }

    let source = [65521u64, 65519, 65497, 65479];
    let target = [65449u64, 65447, 65437];
    let residues = [12345u64, 23456, 34567, 45678];

    assert!(source
        .iter()
        .enumerate()
        .all(|(i, &a)| { source.iter().skip(i + 1).all(|&b| gcd(a, b) == 1) }));

    measure(
        "multiprecision_base_extension source=4 target=3",
        1000,
        || {
            black_box(
                exact_centered_base_extend_multiprecision(
                    black_box(&residues),
                    black_box(&source),
                    black_box(&target),
                )
                .unwrap(),
            );
        },
    );

    let q = [65521u64, 65519];
    let p = [65449u64, 65447, 65437];
    let t = 3u64;
    let q_product = product(&q);
    let p_product = product(&p);

    let combined = q.iter().chain(p.iter()).copied().collect::<Vec<_>>();
    assert!(combined
        .iter()
        .enumerate()
        .all(|(i, &a)| { combined.iter().skip(i + 1).all(|&b| gcd(a, b) == 1) }));

    println!("QP basis: Q={q:?}, P={p:?}, t={t}");
    println!("Q product={q_product}, P product={p_product}");

    for n in [2usize, 4, 8, 16, 32] {
        assert!(p_product > t as u128 * n as u128 * q_product + 1);

        let a0 = encode_small_polynomial(n, &q, 17);
        let a1 = encode_small_polynomial(n, &q, 31);
        let b0 = encode_small_polynomial(n, &q, 47);
        let b1 = encode_small_polynomial(n, &q, 61);

        let iterations = (200 / n).max(5);

        measure(
            &format!("integrated_qp_scale_round N={n}, Q limbs=2, P limbs=3"),
            iterations,
            || {
                black_box(
                    exact_qp_tensor_product_and_scale_round(
                        black_box(&a0),
                        black_box(&a1),
                        black_box(&b0),
                        black_box(&b1),
                        black_box(&q),
                        black_box(&p),
                        t,
                    )
                    .unwrap(),
                );
            },
        );
    }
}
