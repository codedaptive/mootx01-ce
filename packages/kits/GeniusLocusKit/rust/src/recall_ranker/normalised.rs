// normalised: min-max normalises a raw column over the populated slots.

/// Min-max normalise a raw column (NaN = not scored) to [0, 1] over the
/// populated slots, unscored slots as 0 before scaling; an all-zero column
/// stays 0, a non-zero uniform column reads 0.5.
pub fn normalised(column: &[f32], count: usize) -> Vec<f32> {
    if count == 0 { return Vec::new(); }
    let mut copy: Vec<f32> = (0..count).map(|i| if column[i].is_nan() { 0.0 } else { column[i] }).collect();
    let mut lo = copy[0];
    let mut hi = copy[0];
    for v in copy.iter().skip(1) {
        if *v < lo { lo = *v; }
        if *v > hi { hi = *v; }
    }
    let range = hi - lo;
    if range == 0.0 {
        if lo != 0.0 { for v in copy.iter_mut() { *v = 0.5; } }
    } else {
        for v in copy.iter_mut() { *v = (*v - lo) / range; }
    }
    copy
}
