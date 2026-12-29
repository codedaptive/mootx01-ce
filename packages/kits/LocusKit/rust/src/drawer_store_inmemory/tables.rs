//! Table names and the structured drawer column projection.

// ---------------------------------------------------------------------------
// Table names
// ---------------------------------------------------------------------------

pub(crate) const T_DRAWERS: &str = "drawers";
pub(super) const T_TUNNELS: &str = "tunnels";
pub(crate) const T_KG_FACTS: &str = "kg_facts";
pub(super) const T_PROPOSALS: &str = "proposals";
pub(super) const T_ASSOCIATIONS: &str = "associations";
pub(super) const T_LEARNED_REFERENCES: &str = "learned_references";
pub(super) const T_SOURCE_CATALOG: &str = "source_catalog";
pub(super) const T_DIARY: &str = "diary";
pub(super) const T_MANIFEST: &str = "manifest";
pub(super) const T_RECALL_TRACE: &str = "recall_trace";
pub(super) const T_RECALL_RATINGS: &str = crate::recall_rating::RECALL_RATINGS_TABLE;

/// The structured (no-blob) column projection for the `drawers` table: every
/// drawer column EXCEPT `content`. Used by `all_drawers_bounded_projected` so a
/// `.structured` recall scan never reads the content blob and the decoded
/// drawer carries `content == ""` (LocusKit spec § 7.3). Must stay in sync with
/// `schema::drawers_table` minus `content`; `drawer_from_row` decodes the absent
/// `content` column to `""` via `string_value_of(None)`.
pub(super) const DRAWER_STRUCTURED_COLUMNS: &[&str] = &[
    "id",
    "parent_node_id",
    "sourceFile",
    "chunkIndex",
    "addedBy",
    "filedAt",
    "eventTime",
    "embeddingModelID",
    "tombstonedAt",
    "removedByBatch",
    "provenance",
    "adjectiveBitmap",
    "operationalBitmap",
    "lineageID",
    "udcCode",
    "udcFacets",
    "wikidataQID",
    "wikidataQidsSecondary",
    "ext",
    // ssc_facts and the subject trio are short derived text that exists
    // precisely so a candidate row can be judged and rendered without
    // hydrating content, so both ride the structured projection.
    "ssc_facts",
    "subject",
    "subject_pipeline_version",
    "subject_at",
];
