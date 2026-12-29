/// The value that occupies the fourth slot of a stored fact's dedup
/// signature.
///
/// A fact this importer files carries the palace key in `foreign_source_key`.
/// A fact written by an earlier importer carries that same value in
/// `source_drawer_id`. Both placements must produce the identical string, or a
/// re-import duplicates every row. `foreign_record_id` is not read: a triple
/// that names no source key anchors on the empty string, so anchorless facts
/// with equal subject, predicate and object are one claim. A no-key triple is
/// also looked up by its id, separately, in `matches_legacy_triple_id`.
///
/// A locally-filed fact has no foreign key, and its `source_drawer_id` is a
/// local drawer id (or empty), so local rows are unaffected.
pub(crate) fn dedup_anchor(f: &locus_kit::kg_fact::KGFact) -> &str {
    if f.foreign_source_key.is_empty() {
        f.source_drawer_id.as_str()
    } else {
        f.foreign_source_key.as_str()
    }
}
