use crate::fact_enumeration::FactCanonicalValueStore;
use persistence_kit::{Column, RowStore, StorageError, TypedValue};

impl FactCanonicalValueStore {
    pub(crate) fn delete_for_source(rows: &dyn RowStore, source_id: &str) -> Result<(), StorageError> {
        let facts = rows.query("kg_facts", Some(&crate::id_binding::text_id_eq(
            Column::new("kg_facts", "sourceDrawerID"), source_id)), &[], None, None)?;
        let ids = facts.iter().filter_map(|row| match row.get("id") {
            Some(TypedValue::Text(id)) => Some(TypedValue::Text(id.clone())), _ => None,
        }).collect::<Vec<_>>();
        if !ids.is_empty() {
            // A source can carry more facts than one bound list holds.
            persistence_kit::delete_in_chunks(rows, "kg_fact_canonical_values",
                &Column::new("kg_fact_canonical_values", "fact_id"), &ids, None)?;
        }
        Ok(())
    }
}
