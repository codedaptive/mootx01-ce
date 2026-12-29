use harness::SplitMix64;

pub(crate) fn build_adjacency(rng: &mut SplitMix64, n: usize) -> Vec<Vec<(usize, f64)>> {
    (0..n)
        .map(|i| {
            let edge_count = 3 + (rng.next() as usize % 4);
            (0..edge_count)
                .map(|_| {
                    let dst = (rng.next() as usize) % n;
                    let w = 0.1 + rand_f64_01(rng) * 5.0;
                    (dst, w)
                })
                .filter(|(dst, _)| *dst != i)
                .collect()
        })
        .collect()
}

fn rand_f64_01(rng: &mut SplitMix64) -> f64 {
    rng.next() as f64 / u64::MAX as f64
}
