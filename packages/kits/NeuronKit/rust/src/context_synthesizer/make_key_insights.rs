// context_synthesizer/make_key_insights.rs
//
// The `make_key_insights` function.

use locus_kit::provenance::Sensitivity;

use crate::hybrid_recall::DrawerRow;

use super::DrawerRowMeta;

/// First-line excerpts from up to `max_count` provenance-admissible rows.
///
/// Applies the take-then-filter algorithm:
/// take `max_count` rows in stream order, THEN drop any whose provenance
/// sensitivity classifies as non-admissible. Filtering before taking would
/// promote rows below the cut and change output for admissible rows.
///
/// The gate decides from LocusKit's `Sensitivity::from_provenance_fail_closed`
/// decode of the whole `DrawerRowMeta.provenance` word, admitting `Normal`
/// and `Elevated`. Any other tier, including undeclared raws (which the
/// decode reads as `Secret`), contributes nothing (fail closed).
///
/// A missing meta entry — a short or absent `meta` vector at index `i` —
/// contributes nothing (fail closed). Only rows with an entry explicitly
/// present in `meta` are evaluated for admissibility.
pub fn make_key_insights(rows: &[DrawerRow], meta: &[DrawerRowMeta], max_count: usize) -> Vec<String> {
    rows.iter()
        .enumerate()
        .take(max_count)
        .filter_map(|(i, row)| {
            // Missing meta entry: no meta for this row index means fail closed.
            let m = meta.get(i)?;
            // Admit only the Normal and Elevated tiers of the fail-closed decode.
            if matches!(
                Sensitivity::from_provenance_fail_closed(m.provenance),
                Sensitivity::Normal | Sensitivity::Elevated
            ) {
                // Admissible: first line of content is the excerpt.
                let excerpt = match row.content.find('\n') {
                    Some(idx) => row.content[..idx].to_string(),
                    None => row.content.clone(),
                };
                Some(excerpt)
            } else {
                None
            }
        })
        .collect()
}
