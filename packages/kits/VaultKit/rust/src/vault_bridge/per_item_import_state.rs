//! `PerItemImportState`: the fixed snapshot and tunnel dedup state of a per-item import.

use locus_kit::adjectives::AdjectiveSensitivity;
use std::collections::HashSet;
use uuid::Uuid;

/// The fixed import snapshot and shared tunnel deduplication state used by both
/// the size-gated per-item path and S-38's refused-batch retry.
pub(super) struct PerItemImportState<'a> {
    pub(super) existing_lineage_ids: &'a HashSet<Uuid>,
    pub(super) existing_sensitivity: &'a std::collections::HashMap<Uuid, AdjectiveSensitivity>,
    pub(super) tombstoned_lineage_ids: &'a HashSet<Uuid>,
    pub(super) existing_content_by_lineage: &'a std::collections::HashMap<Uuid, String>,
    pub(super) existing_stable_source_key_by_lineage: &'a std::collections::HashMap<Uuid, String>,
    pub(super) existing_tunnel_signatures: &'a mut HashSet<Vec<u8>>,
}
