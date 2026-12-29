// reduction_signals/temporal_text_score.rs
//
// The `temporal_text_score` function.

/// Content-marker temporal currency in `[0, 1]`. A stale marker dominates → 0.0;
/// an explicit current marker → 1.0; otherwise neutral 0.5. Case-folded
/// substring checks.
pub fn temporal_text_score(content: &str) -> f64 {
    if content.is_empty() {
        return 0.5;
    }
    let c = content.to_lowercase();
    // Stale markers dominate: a record that announces it is superseded is stale
    // even if it also contains the word "current" in passing.
    let stale_markers = [
        "superseded", "deprecated", "obsolete", "no longer", "formerly", "outdated",
    ];
    for m in stale_markers {
        if c.contains(m) {
            return 0.0;
        }
    }
    let current_markers = ["current as of", "current ", "as of ", "presently", "now in effect"];
    for m in current_markers {
        if c.contains(m) {
            return 1.0;
        }
    }
    0.5
}
