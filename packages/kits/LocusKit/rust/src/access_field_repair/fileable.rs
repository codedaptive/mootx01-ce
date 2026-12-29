use substrate_lib::row_state::{check_forbidden_combinations, BitmapFields};

/// Whether a written row's bitmaps pass [`check_forbidden_combinations`], with
/// the state read from the adjective's state field (bits 0-5), as the source
/// re-grade reads it. An undeclared state raw is not fileable: its state cannot
/// be named, so the check is not run. The backfill counts such a row in
/// `forbidden_combinations` and still writes it.
pub fn fileable(adjective: i64, operational: i64, provenance: i64) -> bool {
    let Some(state) = crate::fact_source_regrade::declared_state(adjective) else {
        return false;
    };
    check_forbidden_combinations(state, BitmapFields {
        adjective: adjective as u64,
        operational: operational as u64,
        provenance: provenance as u64,
    })
    .is_ok()
}
