use std::time::Duration;

use harness::SplitMix64;
use substrate_kernel::kernel::SubstrateKernel;
use substrate_types::fingerprint256::Fingerprint256;

use super::fingerprint_from_rng::fingerprint_from_rng;
use super::measurement::Measurement;
use super::mode::Mode;
use super::time_loop::time_loop;

pub(crate) fn measure_or_reduce(
    kernel: &dyn SubstrateKernel,
    rng: &mut SplitMix64,
    batch_size: usize,
    warmup: Duration,
    measure: Duration,
) -> (Measurement, Measurement) {
    let inner_count = 8usize;
    let batches_owned: Vec<Vec<Fingerprint256>> = (0..batch_size)
        .map(|_| {
            (0..inner_count)
                .map(|_| fingerprint_from_rng(rng))
                .collect()
        })
        .collect();
    let batches: Vec<&[Fingerprint256]> = batches_owned.iter().map(|v| v.as_slice()).collect();
    let mut out = vec![Fingerprint256::ZERO; batch_size];

    let (it_b, mn_b, mu_b, sd_b) = time_loop(warmup, measure, || {
        kernel.or_reduce_batch(&batches, &mut out);
        out.first().map(|v| v.block0).unwrap_or(0)
    });
    let (it_s, mn_s, mu_s, sd_s) = time_loop(warmup, measure, || {
        for i in 0..batch_size {
            out[i] = kernel.or_reduce_256(batches[i]);
        }
        out.first().map(|v| v.block0).unwrap_or(0)
    });

    let kind = kernel.kind();
    (
        Measurement {
            kernel: kind,
            batch_size,
            mode: Mode::Batched,
            iterations: it_b,
            ns_min: mn_b,
            ns_mean: mu_b,
            ns_stddev: sd_b,
        },
        Measurement {
            kernel: kind,
            batch_size,
            mode: Mode::Sequential,
            iterations: it_s,
            ns_min: mn_s,
            ns_mean: mu_s,
            ns_stddev: sd_s,
        },
    )
}
