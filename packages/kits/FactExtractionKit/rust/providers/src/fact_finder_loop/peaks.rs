//! The kept peaks of the first wave's scores.
use super::{FactFinderLoopParameters, FactFinderLoopPeak, FactFinderPeakMode, EPS};
use std::collections::{BTreeMap, BTreeSet};

/// The kept peaks of every kind in the first wave's scores: kinds in code-point
/// order, then window order.
pub fn peaks(scores: &[BTreeMap<String, f64>], parameters: &FactFinderLoopParameters) -> Vec<FactFinderLoopPeak> {
    let kinds: BTreeSet<&String> = scores.iter().flat_map(BTreeMap::keys).collect();
    let mut out = Vec::new();
    for kind in kinds {
        let series: Vec<f64> = scores.iter().map(|s| s.get(kind).copied().unwrap_or(0.0)).collect();
        out.extend(
            kept_maxima(&series, parameters)
                .into_iter()
                .map(|window| FactFinderLoopPeak { kind: kind.clone(), window, score: series[window] }),
        );
    }
    out
}

fn kept_maxima(series: &[f64], parameters: &FactFinderLoopParameters) -> Vec<usize> {
    let maxima = local_maxima(series);
    match parameters.peak_mode {
        FactFinderPeakMode::Height => maxima
            .into_iter()
            .filter(|&p| series[p] >= parameters.peak_height && prominence(series, p) >= parameters.peak_prominence - EPS)
            .collect(),
        FactFinderPeakMode::Zscore => {
            // Plain left-to-right sums, as the reference's Python 3.11 `sum` adds.
            let n = series.len() as f64;
            let mean = series.iter().fold(0.0, |sum, x| sum + x) / n;
            let sd = (series.iter().fold(0.0, |sum, x| sum + (x - mean) * (x - mean)) / n).sqrt();
            maxima.into_iter().filter(|&p| sd > 0.0 && (series[p] - mean) / sd >= parameters.peak_z - EPS).collect()
        }
    }
}

/// The middle (rounded down) of every maximal run of equal values strictly
/// above both neighbours; a missing neighbour counts as lower.
fn local_maxima(series: &[f64]) -> Vec<usize> {
    let n = series.len();
    let mut out = Vec::new();
    let mut first = 0;
    while first < n {
        let mut last = first;
        while last + 1 < n && series[last + 1] == series[first] {
            last += 1;
        }
        if (first == 0 || series[first - 1] < series[first]) && (last == n - 1 || series[last + 1] < series[first]) {
            out.push((first + last) / 2);
        }
        first = last + 1;
    }
    out
}

/// The peak's height above the higher of its two bases: each side's lowest
/// value before a strictly higher one or the end; a side that never falls
/// below the peak has no base, and with no base the prominence is 0.0.
fn prominence(series: &[f64], peak: usize) -> f64 {
    let height = series[peak];
    let left = series[..peak].iter().rev().take_while(|x| **x <= height).fold(height, |low, x| low.min(*x));
    let right = series[peak + 1..].iter().take_while(|x| **x <= height).fold(height, |low, x| low.min(*x));
    [left, right].into_iter().filter(|base| *base < height).reduce(f64::max).map_or(0.0, |base| height - base)
}
