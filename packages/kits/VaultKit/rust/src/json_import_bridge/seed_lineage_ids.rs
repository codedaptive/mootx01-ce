use uuid::Uuid;

use crate::drawer_mapping::DrawerMapping;

use super::JsonSeedFile;

/// The lineages `file` asks to write, in file order (one per record, derived
/// from the record id). These are the ONLY lineages the resume check can
/// meet in the estate, so they are the only ones looked up there.
pub fn seed_lineage_ids(file: &JsonSeedFile) -> Vec<Uuid> {
    file.records
        .iter()
        .map(|record| DrawerMapping::lineage_id(&record.id))
        .collect()
}
