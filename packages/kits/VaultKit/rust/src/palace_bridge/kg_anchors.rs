use std::collections::HashSet;

use uuid::Uuid;

/// The lineage sets a KG triple is anchored against.
pub(super) struct KgAnchors<'s> {
    pub(super) tombstoned_lineage_ids: &'s HashSet<Uuid>,
    /// Snapshot of ALL lineage IDs in the estate after chroma+entity
    /// imports — so a triple that references a drawer imported in THIS call
    /// passes the anchor check. Triples referencing lineages absent from the
    /// estate (foreign anchors) are rejected and counted as items_skipped.
    pub(super) post_import_lineage_ids: &'s HashSet<Uuid>,
    /// `legacy_kg_signatures` of the pre-import estate; carried here because
    /// `import_kg_triple` already takes seven arguments.
    pub(super) legacy_kg_signatures: &'s HashSet<String>,
}
