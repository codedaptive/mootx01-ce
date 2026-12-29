use std::collections::HashMap;
use substrate_kernel::float_vec_ops;

use super::remove_mean_direction;

/// Pool a bag of terms into a unit vector — the same function for a
/// document and for a query.
///
/// - `terms`: the keyword tokens of the text (order and repetition are
///   irrelevant — reduced to a UTF-8-ordered set).
/// - `vectors`: term → context vector, every vector `dimension` long.
/// - `idf`: term → smoothed IDF weight fitted at training time.
/// - `mean_direction`: the unit corpus-mean direction fitted at training
///   time (`dimension` long), or empty to skip centring.
///
/// Returns `(vector, hits)`: the pooled unit vector, or `None` when nothing
/// contributed or the result collapsed to zero; and how many distinct terms
/// had a context vector (0 means every term was OOV — a vocabulary miss).
pub fn pool(
    terms: &[String],
    vectors: &HashMap<String, Vec<f32>>,
    idf: &HashMap<String, f32>,
    mean_direction: &[f32],
    dimension: usize,
) -> (Option<Vec<f32>>, usize) {
    let mut distinct: Vec<&str> = terms.iter().map(String::as_str).collect();
    distinct.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    distinct.dedup();
    let mut sum = vec![0.0f32; dimension];
    let mut hits = 0usize;
    for term in distinct {
        let Some(cv) = vectors.get(term) else { continue };
        if cv.len() != dimension {
            continue;
        }
        hits += 1;
        // idf == 0 (a term in every document) or no fitted weight: adding
        // 0·cv leaves the sum unchanged, so skip the loop.
        let weight = match idf.get(term) {
            Some(&w) if w > 0.0 => w,
            _ => continue,
        };
        for d in 0..dimension {
            sum[d] += weight * cv[d];
        }
    }
    if hits == 0 {
        return (None, 0);
    }
    let unit = float_vec_ops::l2_normalize(sum);
    let centred = remove_mean_direction(&unit, mean_direction);
    let result = float_vec_ops::l2_normalize(centred);
    if result.iter().all(|&x| x == 0.0) {
        (None, hits)
    } else {
        (Some(result), hits)
    }
}
