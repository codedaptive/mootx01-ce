//! vault_class_marker.rs — the vault-class mark on drawers captured by vault
//! import (rulings J2 A and V1 A): LocusKit
//! `DrawerFeatureFlags::IS_VAULT_CLASS`, operational bit 30. The Jev judge's
//! sensitivity gate reads it and keeps a vault-class drawer's text on the
//! device.
//!
//! `DrawerMapping::make_capture_frame` sets the bit on every frame a vault
//! import builds. Drawers imported before that carry no bit-30 mark, so
//! `mootx01 upgrade` runs [`backfill`] once per estate. A drawer is marked when
//! it matches LocusKit's vault-import rule (`locus_kit::vault_import_rule::matches`:
//! channel `ImportedFile`, `addedBy` not the JSON or palace importer's fixed
//! actor), the same function the Jev gate and the inbound sync seam read. A
//! re-import of an unchanged note writes nothing, so this step, not a
//! re-import, is what marks drawers imported before. The rule errs toward
//! marking, so a drawer filed over MCP with no channel argument (stamped
//! `importedFile` by older ARIA handlers) is marked too: its text never reaches
//! the cloud judge.
//!
//! The step sets bit 30 and writes no other bit. Bit 18 (the reserved locked
//! zone, SPEC_LOCKED_ZONE) is untouched by this and every other upgrade step
//! (ruling R2 A).
//!
//! Projected read, then one update per row with the literal new bitmap (the
//! row store has no bitwise UPDATE), in one transaction; a second run finds no
//! row to change. SQLite estates only: PostgreSQL is forward-only, so the
//! upgrade step skips it.

use std::collections::BTreeMap;

use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::error::LocusKitError;
use locus_kit::vault_import_rule;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use persistence_kit::{IsolationLevel, Storage, StorageError, StorageResult};

/// Every drawer in `storage` that matches LocusKit's vault-import rule
/// (`locus_kit::vault_import_rule::matches`) gains the vault-class bit 30; no
/// other bit changes. Returns how many drawers changed; 0 on a second run.
pub fn backfill(storage: &dyn Storage) -> StorageResult<usize> {
    let vault_class = DrawerFeatureFlags::IS_VAULT_CLASS;
    locus_kit::schema::open_current(storage, false).map_err(storage_error)?;
    let mut marked = 0usize;
    storage.transaction(IsolationLevel::Serializable, &mut |transaction| {
        marked = 0;
        let rows = transaction.row_store().query_projected(
            "drawers",
            &["id", "addedBy", "operationalBitmap"],
            None,
            &[],
            None,
            None,
        )?;
        for row in &rows {
            let Some(TypedValue::Text(id)) = row.get("id") else { continue };
            let Some(TypedValue::Text(added_by)) = row.get("addedBy") else { continue };
            let current = match row.get("operationalBitmap") {
                Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => *value,
                _ => continue,
            };
            if !vault_import_rule::matches(current, Some(added_by)) || current & vault_class != 0 {
                continue;
            }
            let values = BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(current | vault_class))]);
            marked += transaction.row_store().update(
                "drawers",
                values,
                &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.clone())),
            )?;
        }
        Ok(())
    })?;
    Ok(marked)
}

fn storage_error(error: LocusKitError) -> StorageError {
    match error {
        LocusKitError::Storage(storage) => storage,
        LocusKitError::MigrationRequired { stored, required } => StorageError::FrozenSchemaRequiresMigration {
            kit_id: locus_kit::schema::KIT_ID.to_string(),
            stored_version: i32::try_from(stored).unwrap_or(i32::MAX),
            declared_version: i32::try_from(required).unwrap_or(i32::MAX),
        },
        other => StorageError::BackendError { underlying: other.to_string() },
    }
}
