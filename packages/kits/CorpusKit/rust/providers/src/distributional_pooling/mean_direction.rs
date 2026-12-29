use std::collections::HashMap;
use substrate_kernel::float_vec_ops;

/// Fit the unit corpus-mean direction from the vector table and the
/// maintained document frequencies:
/// `m̂ = l2_normalize(Σ_t df(t)·idf(t)·vector(t))`, keys in UTF-8 order.
///
/// Returns an empty vector when nothing contributed (no terms, or every term
/// has df 0 or idf 0), which `pool` treats as "no centring".
pub fn mean_direction(
    vectors: &HashMap<String, Vec<f32>>,
    idf: &HashMap<String, f32>,
    document_frequency: impl Fn(&str) -> usize,
    dimension: usize,
) -> Vec<f32> {
    let mut ordered: Vec<&String> = vectors.keys().collect();
    ordered.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    let mut sum = vec![0.0f32; dimension];
    for term in ordered {
        let cv = &vectors[term];
        if cv.len() != dimension {
            continue;
        }
        let weight = match idf.get(term.as_str()) {
            Some(&w) if w > 0.0 => w,
            _ => continue,
        };
        let df = document_frequency(term.as_str());
        if df == 0 {
            continue;
        }
        // (df as f32) * idf first, then scaled into the accumulator. The two-step
        // order fixes the float rounding in both ports.
        let coefficient = (df as f32) * weight;
        for d in 0..dimension {
            sum[d] += coefficient * cv[d];
        }
    }
    let unit = float_vec_ops::l2_normalize(sum);
    if unit.iter().any(|&x| x != 0.0) {
        unit
    } else {
        Vec::new()
    }
}
