use std::hint::black_box;
use std::time::{Duration, Instant};

pub(crate) fn time_loop<F: FnMut() -> u64>(
    warmup: Duration,
    measure: Duration,
    mut body: F,
) -> (u64, u64, u64, u64) {
    let warmup_end = Instant::now() + warmup;
    while Instant::now() < warmup_end {
        black_box(body());
    }

    // A fast single call can fall below clock resolution and measure as zero.
    // Double the batch toward a measurable 10 us span, stopping at 2^20 calls
    // even if calibration does not reach that span.
    let mut calls_per_sample = 1u64;
    while calls_per_sample < (1 << 20) {
        let t0 = Instant::now();
        let mut checksum = 0u64;
        for _ in 0..calls_per_sample {
            checksum ^= body();
        }
        let elapsed = t0.elapsed().as_nanos();
        black_box(checksum);
        if elapsed >= 10_000 {
            break;
        }
        calls_per_sample *= 2;
    }

    let mut samples: Vec<u64> = Vec::with_capacity(1 << 16);
    let measure_end = Instant::now() + measure;
    while Instant::now() < measure_end {
        let t0 = Instant::now();
        let mut checksum = 0u64;
        for _ in 0..calls_per_sample {
            checksum ^= body();
        }
        let dt = t0.elapsed().as_nanos() as u64;
        black_box(checksum);
        samples.push((dt + calls_per_sample - 1) / calls_per_sample);
    }

    let sample_count = samples.len() as u64;
    if sample_count == 0 {
        return (0, 0, 0, 0);
    }
    let iters = sample_count * calls_per_sample;
    let min = *samples.iter().min().unwrap_or(&0);
    let sum: u128 = samples.iter().map(|n| *n as u128).sum();
    let mean = (sum / (sample_count as u128)) as u64;
    let var: u128 = samples
        .iter()
        .map(|n| {
            let d = (*n as i128) - (mean as i128);
            (d * d) as u128
        })
        .sum::<u128>()
        / (sample_count as u128);
    let stddev = (var as f64).sqrt() as u64;
    (iters, min, mean, stddev)
}
