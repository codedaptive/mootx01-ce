// fdc_matcher/build_norms.rs — build_norms, construction phase M5.

use std::collections::HashMap;

/// M5 norms: per code, sqrt(|sig|) for ScoreMode::Cosine and sqrt(Σ idf²) for
/// ScoreMode::IdfCosine. The idf sum runs over the ascending TermID slice, so
/// the f64 rounding is fixed.
pub(super) fn build_norms(
    sig_term_ids: &HashMap<String, Vec<usize>>,
    idf_by_id: &[f64],
) -> (HashMap<String, f64>, HashMap<String, f64>) {
    let mut sig_norm: HashMap<String, f64> = HashMap::with_capacity(sig_term_ids.len());
    let mut sig_idf_norm: HashMap<String, f64> = HashMap::with_capacity(sig_term_ids.len());
    for (code, ids) in sig_term_ids {
        sig_norm.insert(
            code.clone(),
            if ids.is_empty() {
                0.0
            } else {
                (ids.len() as f64).sqrt()
            },
        );
        let mut ss = 0.0f64;
        for &id in ids {
            let w = idf_by_id[id];
            ss += w * w;
        }
        sig_idf_norm.insert(code.clone(), if ss > 0.0 { ss.sqrt() } else { 0.0 });
    }
    (sig_norm, sig_idf_norm)
}
