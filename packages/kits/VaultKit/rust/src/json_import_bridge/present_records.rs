use std::collections::HashSet;

use uuid::Uuid;

use crate::drawer_mapping::DrawerMapping;
use crate::error::{verb_dispatch_failure, locus_kit_failure, VaultKitError};
use crate::lock_coordinator::lock_coordinator;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;

use super::{first_mismatch, JsonImportBridge, JsonSeedFile, JsonSeedRecord, PresentRecord};

impl JsonImportBridge {
    pub fn present_records(
        &self,
        file: &JsonSeedFile,
        handle: &EstateHandle,
        occupied: &HashSet<Uuid>,
        default_wing: Option<&str>,
    ) -> Result<std::collections::HashMap<String, PresentRecord>, VaultKitError> {
        Self::present_records_in(&lock_coordinator(&self.coordinator), file, handle, occupied, default_wing)
    }

    pub(super) fn present_records_in(
        coordinator: &EstateCoordinator,
        file: &JsonSeedFile,
        handle: &EstateHandle,
        occupied: &HashSet<Uuid>,
        default_wing: Option<&str>,
    ) -> Result<std::collections::HashMap<String, PresentRecord>, VaultKitError> {
        let mut present = std::collections::HashMap::new();
        if occupied.is_empty() {
            return Ok(present);
        }
        let candidates: Vec<(usize, &JsonSeedRecord)> = file
            .records
            .iter()
            .enumerate()
            .filter(|(_, record)| occupied.contains(&DrawerMapping::lineage_id(&record.id)))
            .collect();
        for slice in candidates.chunks(crate::import_policy::BULK_WINDOW) {
            let lineages: Vec<Uuid> = slice
                .iter()
                .map(|(_, record)| DrawerMapping::lineage_id(&record.id))
                .collect();
            let rows = coordinator
                .drawers_carrying_lineages(handle, &lineages)
                .map_err(verb_dispatch_failure)?;
            let mut rows_by_lineage: std::collections::HashMap<Uuid, Vec<&locus_kit::drawer::Drawer>> =
                std::collections::HashMap::new();
            for row in &rows {
                rows_by_lineage.entry(row.lineage_id).or_default().push(row);
            }
            let parent_ids: Vec<String> = rows.iter().map(|row| row.parent_node_id.clone()).collect();
            let names = coordinator
                .estate_for(handle)
                .map_err(|e| VaultKitError::VerbError(format!("{e}")))?
                .resolve_drawer_node_names(&parent_ids)
                .map_err(|e| locus_kit_failure("resolveNodeNames", e))?;
            for (index, record) in slice {
                let lineage = DrawerMapping::lineage_id(&record.id);
                let mut first_reason: Option<&'static str> = None;
                let mut matched: Option<&locus_kit::drawer::Drawer> = None;
                for row in rows_by_lineage.get(&lineage).map(Vec::as_slice).unwrap_or(&[]) {
                    match first_mismatch(record, row, names.get(&row.parent_node_id), default_wing) {
                        Some(reason) => first_reason = first_reason.or(Some(reason)),
                        None => {
                            matched = Some(row);
                            break;
                        }
                    }
                }
                let Some(matched) = matched else {
                    return Err(VaultKitError::AdapterError(format!(
                        "record[{index}] (id \"{}\"): lineage collision — this id's lineage already exists in the estate with different {} (resume skips only records stored exactly as the seed says; the JSON lane never overwrites)",
                        record.id,
                        first_reason.unwrap_or("content")
                    )));
                };
                present.insert(
                    record.id.clone(),
                    PresentRecord {
                        drawer_id: matched.id.clone(),
                        parent_node_id: matched.parent_node_id.clone(),
                        subject_missing: record.subject.is_some() && matched.subject.is_none(),
                    },
                );
            }
        }
        Ok(present)
    }
}
