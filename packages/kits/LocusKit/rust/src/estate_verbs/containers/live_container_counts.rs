use crate::error::LocusKitError;
use crate::estate::Estate;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::Column;
use std::collections::HashMap;

fn container_count_key(stored: &str) -> String {
    let key = crate::id_binding::id_key(stored);
    if crate::id_binding::text_id_spellings(&key).iter().any(|spelling| spelling == stored) {
        key
    } else {
        stored.to_string()
    }
}

impl Estate {
    pub fn live_container_counts(&self) -> Result<HashMap<String, usize>, LocusKitError> {
        let storage = self.store.storage().ok_or_else(|| {
            LocusKitError::DatabaseUnavailable("live_container_counts: no storage".to_string())
        })?;
        let groups = storage
            .row_store()
            .count_grouped(
                "drawers",
                &persistence_kit::GroupKey::Column("parent_node_id".to_string()),
                Some(&StoragePredicate::IsNull(Column::new("drawers", "tombstonedAt"))),
            )
            .map_err(LocusKitError::Storage)?;
        let mut counts = HashMap::new();
        for group in groups {
            let Some(key) = group.key else { continue };
            if group.count > 0 {
                *counts.entry(container_count_key(&key)).or_insert(0) += group.count;
            }
        }
        Ok(counts)
    }
}
