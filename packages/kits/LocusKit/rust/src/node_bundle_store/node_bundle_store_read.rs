use crate::error::LocusKitError;
use persistence_kit::predicate::{OrderClause, OrderDirection, StoragePredicate};
use persistence_kit::types::{Column, StorageRow, TypedValue};
use substrate_types::count_vector::CountVector256;

use super::table::TABLE;
use super::{BundleKind, NodeBundleStore, RoomBundle};

impl NodeBundleStore {
    /// Read a node's bundle, or `None` if it has not been materialized.
    pub fn get(
        &self,
        wing: &str,
        room: &str,
        kind: BundleKind,
    ) -> Result<Option<CountVector256>, LocusKitError> {
        let row_store = self.storage.row_store();
        let predicate = StoragePredicate::all(vec![
            StoragePredicate::Eq(
                Column::new(TABLE, "wing"),
                TypedValue::Text(wing.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new(TABLE, "room"),
                TypedValue::Text(room.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new(TABLE, "bundleKind"),
                TypedValue::Text(kind.as_str().to_string()),
            ),
        ]);
        let rows = row_store
            .query(TABLE, Some(&predicate), &[], Some(1), None)
            .map_err(LocusKitError::Storage)?;
        match rows.first() {
            None => Ok(None),
            Some(row) => Ok(Some(Self::bundle_from_row(row)?)),
        }
    }

    /// All room-level bundles of one kind under a wing, excluding the
    /// wing-level roll-up row (`room == ""`). Used by the wing
    /// roll-up. Returned ordered by `room` ascending.
    pub fn rooms(&self, wing: &str, kind: BundleKind) -> Result<Vec<RoomBundle>, LocusKitError> {
        let row_store = self.storage.row_store();
        let predicate = StoragePredicate::all(vec![
            StoragePredicate::Eq(
                Column::new(TABLE, "wing"),
                TypedValue::Text(wing.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new(TABLE, "bundleKind"),
                TypedValue::Text(kind.as_str().to_string()),
            ),
            StoragePredicate::Not(Box::new(StoragePredicate::Eq(
                Column::new(TABLE, "room"),
                TypedValue::Text(Self::WING_ROLLUP_ROOM.to_string()),
            ))),
        ]);
        let order = [OrderClause::new(
            Column::new(TABLE, "room"),
            OrderDirection::Ascending,
        )];
        let rows = row_store
            .query(TABLE, Some(&predicate), &order, None, None)
            .map_err(LocusKitError::Storage)?;
        let mut out = Vec::with_capacity(rows.len());
        for row in &rows {
            out.push(RoomBundle {
                room: string_value_of(row.get("room")),
                bundle: Self::bundle_from_row(row)?,
            });
        }
        Ok(out)
    }

    // -------------------------------------------------------------
    // Row decoding
    // -------------------------------------------------------------

    fn bundle_from_row(row: &StorageRow) -> Result<CountVector256, LocusKitError> {
        let n_raw = i64_value_of(row.get("n"));
        // SQLite stores n as INTEGER. Truncate to u32 so both ports read the same value.
        let n = n_raw as u32;
        let blob = blob_value_of(row.get("counts"));
        Self::decode_counts(&blob, n)
    }
}

// MARK: - TypedValue accessors

fn i64_value_of(v: Option<&TypedValue>) -> i64 {
    match v {
        Some(TypedValue::Int(i)) => *i,
        Some(TypedValue::Bitmap(i)) => *i,
        _ => 0,
    }
}

fn string_value_of(v: Option<&TypedValue>) -> String {
    match v {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => String::new(),
    }
}

fn blob_value_of(v: Option<&TypedValue>) -> Vec<u8> {
    match v {
        Some(TypedValue::Blob(b)) => b.clone(),
        _ => Vec::new(),
    }
}
