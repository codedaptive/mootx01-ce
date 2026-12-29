use std::time::Duration;

use harness::SplitMix64;
use substrate_kernel::kernel::SubstrateKernel;

use super::batch_sizes::BATCH_SIZES;
use super::measure_hamming::measure_hamming;
use super::measure_or_reduce::measure_or_reduce;
use super::measure_simhash::measure_simhash;
use super::measurement::Measurement;
use super::op::Op;

pub(crate) fn measure_one_op(
    op: Op,
    kernel: &dyn SubstrateKernel,
    rng: &mut SplitMix64,
    warmup: Duration,
    measure: Duration,
) -> Vec<Measurement> {
    let mut out: Vec<Measurement> = Vec::with_capacity(BATCH_SIZES.len() * 2);
    for &bs in BATCH_SIZES.iter() {
        let (b, s) = match op {
            Op::HammingDistanceBatch => measure_hamming(kernel, rng, bs, warmup, measure),
            Op::SimhashBlockBatch => measure_simhash(kernel, rng, bs, warmup, measure),
            Op::OrReduceBatch => measure_or_reduce(kernel, rng, bs, warmup, measure),
        };
        eprintln!(
            "    bs={:>5}  batched: {:>7}ns  sequential: {:>7}ns",
            bs, b.ns_min, s.ns_min
        );
        out.push(b);
        out.push(s);
    }
    out
}
