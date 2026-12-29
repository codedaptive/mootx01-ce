//! decode_registry_hlc: the snapshot registry's HLC decode, from the
//! full-precision `physical_time`, `logical_count` and `node_id` columns
//! (never from the packed `hlc` column, which keeps only 40 bits of
//! physical time).
//!
//! Decode rules: an absent column or `Null` reads 0; the
//! logical and node values must fit `i32` exactly (`i32::try_from`, the
//! twin of Swift's `Int32(exactly:)`). Any other value is a corrupt stored
//! value. The Swift port (`SnapshotRegistryOps+DecodeRegistryHlc.swift`)
//! uses the same decode rules.

use super::corrupt_registry_value::corrupt_registry_value;
use crate::error::StorageResult;
use crate::types::{StorageRow, TypedValue};
use substrate_types::hlc::HLC;

/// Builds a registry row's HLC from its three full-precision columns,
/// checked in the order physical_time, logical_count, node_id.
///
/// An absent column or `Null` reads 0. A row written before the columns
/// existed holds their NOT NULL DEFAULT 0 after the addColumn backfill
/// (SPEC I-7b (a)), so it reads as HLC zero, which pins every row at or
/// above zero, the safe side for GC. A column of any other variant, or a logical or node value
/// outside `i32`, is `StorageError::CorruptStoredValue` naming the first
/// failing column.
pub(crate) fn decode_registry_hlc(row: &StorageRow) -> StorageResult<HLC> {
    let physical = registry_int(row, "physical_time")?;
    let logical = registry_i32(row, "logical_count")?;
    let node = registry_i32(row, "node_id")?;
    Ok(HLC::new(physical, logical, node))
}

/// One HLC component column: `Int(v)` is v, absent or `Null` is 0, any
/// other variant is corrupt.
fn registry_int(row: &StorageRow, column: &str) -> StorageResult<i64> {
    match row.get(column) {
        Some(TypedValue::Int(v)) => Ok(*v),
        None | Some(TypedValue::Null) => Ok(0),
        Some(other) => Err(corrupt_registry_value(column, other)),
    }
}

/// A component column that must also fit `i32` exactly.
fn registry_i32(row: &StorageRow, column: &str) -> StorageResult<i32> {
    let value = registry_int(row, column)?;
    i32::try_from(value).map_err(|_| corrupt_registry_value(column, &TypedValue::Int(value)))
}
