use std::hint::black_box;
use std::time::{Duration, Instant};

fn stats(samples: &[u128]) -> (u128, u128, u128) {
    if samples.is_empty() {
        return (0, 0, 0);
    }
    let min = *samples.iter().min().unwrap();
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

pub(crate) fn measure<F>(
    warmup: Duration,
    window: Duration,
    mut body: F,
) -> Result<(usize, u128, u128, u128), Box<dyn std::error::Error>>
where
    F: FnMut() -> Result<u32, Box<dyn std::error::Error>>,
{
    let warm = Instant::now();
    while warm.elapsed() < warmup {
        black_box(body()?);
    }
    let start_window = Instant::now();
    let mut samples = Vec::new();
    while start_window.elapsed() < window {
        let start = Instant::now();
        black_box(body()?);
        samples.push(start.elapsed().as_nanos());
    }
    let (min, mean, stddev) = stats(&samples);
    Ok((samples.len(), min, mean, stddev))
}
