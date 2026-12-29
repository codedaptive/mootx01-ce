use std::time::Duration;

use harness::SplitMix64;
use substrate_kernel::kernel::SubstrateKernel;
use substrate_types::hyperplane::HyperplaneFamily;

use super::expand_seed_to_32::expand_seed_to_32;
use super::measurement::Measurement;
use super::mode::Mode;
use super::time_loop::time_loop;

pub(crate) fn measure_simhash(
    kernel: &dyn SubstrateKernel,
    rng: &mut SplitMix64,
    batch_size: usize,
    warmup: Duration,
    measure: Duration,
) -> (Measurement, Measurement) {
    let block_index = 0usize;
    let input_bit_length = 192usize;
    let input_word_count = (input_bit_length + 63) / 64;
    let hyperplane_seed = rng.next();
    let seed_bytes = expand_seed_to_32(hyperplane_seed);
    let family = HyperplaneFamily::generate(&seed_bytes, block_index, input_bit_length, 1.0);

    let inputs_owned: Vec<Vec<u64>> = (0..batch_size)
        .map(|_| (0..input_word_count).map(|_| rng.next()).collect())
        .collect();
    let inputs: Vec<&[u64]> = inputs_owned.iter().map(|v| v.as_slice()).collect();
    let mut out = vec![0u64; batch_size];

    let (it_b, mn_b, mu_b, sd_b) = time_loop(warmup, measure, || {
        kernel.simhash_block_batch(&inputs, &family, &mut out);
        out.first().copied().unwrap_or(0)
    });
    let (it_s, mn_s, mu_s, sd_s) = time_loop(warmup, measure, || {
        for i in 0..batch_size {
            out[i] = kernel.simhash_block(inputs[i], &family);
        }
        out.first().copied().unwrap_or(0)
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
