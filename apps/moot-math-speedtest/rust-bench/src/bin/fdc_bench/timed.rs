use std::hint::black_box;
use std::time::{Duration, Instant};

fn stats(samples: &[u128]) -> (u128, u128, u128) {
    let min = *samples.iter().min().unwrap_or(&0);
    if samples.is_empty() {
        return (min, 0, 0);
    }
    let mean = samples.iter().map(|&x| x as f64).sum::<f64>() / samples.len() as f64;
    let variance = samples
        .iter()
        .map(|&x| {
            let d = x as f64 - mean;
            d * d
        })
        .sum::<f64>()
        / samples.len() as f64;
    (min, mean.round() as u128, variance.sqrt().round() as u128)
}

pub(crate) fn timed<F>(warmup: Duration, window: Duration, mut body: F) -> (usize, u128, u128, u128)
where
    F: FnMut() -> usize,
{
    let warm = Instant::now();
    while warm.elapsed() < warmup {
        black_box(body());
    }
    let begin = Instant::now();
    let mut samples = Vec::new();
    while begin.elapsed() < window {
        let start = Instant::now();
        black_box(body());
        samples.push(start.elapsed().as_nanos());
    }
    let (min, mean, stddev) = stats(&samples);
    (samples.len(), min, mean, stddev)
}
