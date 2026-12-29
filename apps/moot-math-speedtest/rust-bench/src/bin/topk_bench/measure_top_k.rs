use std::time::Duration;

use harness::SplitMix64;
use substrate_kernel::kernel::SubstrateKernel;
use substrate_types::fingerprint256::Fingerprint256;

use super::fingerprint_from_rng::fingerprint_from_rng;
use super::time_loop::time_loop;
use super::top_k_measurement::TopKMeasurement;

pub(crate) fn measure_top_k(
    kernel: &dyn SubstrateKernel,
    rng: &mut SplitMix64,
    n: usize,
    k: usize,
    warmup: Duration,
    measure: Duration,
) -> TopKMeasurement {
    let probe = fingerprint_from_rng(rng);
    let candidates: Vec<Fingerprint256> = (0..n).map(|_| fingerprint_from_rng(rng)).collect();
    // Sink reads result.1 (distance) so the hot loop is neither
    // dead-code eliminated nor hoisted out of the timing loop.
    let mut sink: u32 = 0;

    let (iters, min, mean, stddev) = time_loop(warmup, measure, || {
        let result = kernel.hamming_top_k(&probe, &candidates, k);
        if !result.is_empty() {
            sink = sink.wrapping_add(result[0].1);
        }
    });
    if sink == 0xDEADBEEF {
        eprintln!("# sink: {}", sink);
    }

    TopKMeasurement {
        kernel: kernel.kind(),
        n,
        k,
        iterations: iters,
        ns_min: min,
        ns_mean: mean,
        ns_stddev: stddev,
    }
}
