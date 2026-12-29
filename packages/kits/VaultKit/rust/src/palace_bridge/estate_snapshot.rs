use std::collections::{HashMap, HashSet};

use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity};
use uuid::Uuid;

pub(super) struct EstateSnapshot<'s> {
    pub(super) existing_lineage_ids: &'s HashSet<Uuid>,
    pub(super) existing_sensitivity: &'s HashMap<Uuid, AdjectiveSensitivity>,
    pub(super) tombstoned_lineage_ids: &'s HashSet<Uuid>,
    pub(super) existing_content_by_lineage: &'s HashMap<Uuid, String>,
    pub(super) existing_exportability: &'s HashMap<Uuid, AdjectiveExportability>,
    pub(super) existing_drawer_id_by_lineage: &'s HashMap<Uuid, String>,
}
