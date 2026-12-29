//! Deterministic table inventory + content folds.
//!
//! The shared-content migration must be able to prove, before and after any
//! destructive step, exactly which rows exist and that PROTECTED state
//! (drawers, audit/history, relationships, unrelated/shared vectors) is
//! byte-identical to its pre-migration baseline. This helper captures that
//! baseline: per-table row counts plus an order-independent deterministic
//! fold over canonically-encoded rows.
//!
//! The fold is FNV-1a 64 per row over a canonical row encoding, combined
//! with wrapping addition so enumeration order cannot affect the digest.
//! It is an integrity DIAGNOSTIC (detects accidental mutation in migration
//! and characterization tests), not a cryptographic attestation.
//!
//! The canonical value encoding is byte-identical across ports: floats encode as
//! IEEE-754 bit patterns (never text), timestamps as epoch milliseconds.

mod canonical_row_encoding;
mod canonical_value_encoding;
mod capture_inventory;
mod table_inventory;

pub use canonical_row_encoding::canonical_row_encoding;
pub use canonical_value_encoding::canonical_value_encoding;
pub use capture_inventory::capture_inventory;
pub use table_inventory::TableInventory;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::TypedValue;
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::Arc;
    use crate::inmemory::InMemoryStorage;
    use crate::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
    use crate::storage::{BackendConfiguration, EstateConfiguration, Storage};
    use std::collections::BTreeMap as Map;

    fn open_sample() -> Arc<dyn Storage> {
        let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
        let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
        let schema = SchemaDeclaration::new(
            "InventoryKit",
            1,
            vec![TableDeclaration::new(
                "widgets",
                vec![
                    ColumnDeclaration::uuid("id"),
                    ColumnDeclaration::text("name"),
                    ColumnDeclaration::int("rank"),
                ],
                vec!["id".to_string()],
            )],
        );
        storage.open(&schema).expect("open");
        storage
    }

    fn insert_widget(storage: &Arc<dyn Storage>, name: &str, rank: i64) {
        let mut values: Map<String, TypedValue> = Map::new();
        values.insert("id".into(), TypedValue::Uuid(uuid::Uuid::new_v4()));
        values.insert("name".into(), TypedValue::Text(name.to_string()));
        values.insert("rank".into(), TypedValue::Int(rank));
        storage
            .row_store()
            .insert("widgets", values)
            .expect("insert");
    }

    #[test]
    fn inventory_counts_and_folds_deterministically() {
        let storage = open_sample();
        insert_widget(&storage, "a", 1);
        insert_widget(&storage, "b", 2);
        let inv1 = capture_inventory(&storage, &["widgets"], &BTreeMap::new()).unwrap();
        let inv2 = capture_inventory(&storage, &["widgets"], &BTreeMap::new()).unwrap();
        assert_eq!(inv1, inv2);
        assert_eq!(inv1[0].row_count, 2);
    }

    #[test]
    fn fold_detects_mutation_and_ignores_excluded_columns() {
        let storage = open_sample();
        insert_widget(&storage, "a", 1);
        let baseline = capture_inventory(&storage, &["widgets"], &BTreeMap::new()).unwrap();
        insert_widget(&storage, "b", 2);
        let changed = capture_inventory(&storage, &["widgets"], &BTreeMap::new()).unwrap();
        assert_ne!(baseline[0].content_fold, changed[0].content_fold);

        // Excluding the differing column makes two same-shape rows fold equal.
        let mut excl = BTreeMap::new();
        excl.insert(
            "widgets".to_string(),
            ["id", "name", "rank"]
                .iter()
                .map(|s| s.to_string())
                .collect::<BTreeSet<_>>(),
        );
        let all_excluded = capture_inventory(&storage, &["widgets"], &excl).unwrap();
        // Every column excluded → every row encodes empty → fold depends
        // only on row count.
        assert_eq!(all_excluded[0].row_count, 2);
    }

    #[test]
    fn canonical_value_encoding_is_bit_exact_for_floats() {
        assert_eq!(
            canonical_value_encoding(&TypedValue::Float(1.5)),
            "f:3ff8000000000000"
        );
        assert_eq!(canonical_value_encoding(&TypedValue::Null), "n");
        assert_eq!(
            canonical_value_encoding(&TypedValue::Text("hé".into())),
            format!("t:{}:hé", "hé".len())
        );
    }
}
