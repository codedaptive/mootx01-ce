use std::time::{Duration, Instant};

pub(crate) fn time_loop<F: FnMut()>(warmup: Duration, measure: Duration, mut f: F) -> (u64, u128, u128, u128) {
    let warm_until = Instant::now() + warmup;
    while Instant::now() < warm_until {
        f();
    }
    // Batch sub-tick operations until one timed sample spans at least 10 µs;
    // report the divided per-call duration and the true total call count.
    let mut calls_per_sample: u64 = 1;
    while calls_per_sample < 1_048_576 {
        let t0 = Instant::now();
        for _ in 0..calls_per_sample {
            f();
        }
        if t0.elapsed() >= Duration::from_micros(10) {
            break;
        }
        calls_per_sample *= 2;
    }
    let measure_until = Instant::now() + measure;
    let mut samples: Vec<u128> = Vec::with_capacity(1024);
    while Instant::now() < measure_until {
        let t0 = Instant::now();
        for _ in 0..calls_per_sample {
            f();
        }
        let elapsed = t0.elapsed().as_nanos();
        let divisor = calls_per_sample as u128;
        samples.push((elapsed + divisor - 1) / divisor);
    }
    let n = samples.len() as u128;
    if n == 0 {
        return (0, 0, 0, 0);
    }
    let min = *samples.iter().min().unwrap();
    let sum: u128 = samples.iter().sum();
    let mean = sum / n;
    let var: u128 = samples
        .iter()
        .map(|s| {
            let d = if *s > mean { s - mean } else { mean - s };
            d * d
        })
        .sum::<u128>()
        / n;
    let stddev = (var as f64).sqrt() as u128;
    (n as u64 * calls_per_sample, min, mean, stddev)
}
