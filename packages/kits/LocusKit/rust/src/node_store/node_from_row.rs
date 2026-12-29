use crate::error::LocusKitError;
use crate::node::Node;
use persistence_kit::types::{StorageRow, TypedValue};
use substrate_types::hlc::HLC;
use substrate_types::merkle_root::MerkleRoot;
use uuid::Uuid;

use super::T_NODES;

// ---------------------------------------------------------------------------
// Row decoding
// ---------------------------------------------------------------------------

/// Decode a `nodes` row into a `Node`.
///
/// Handles SQLite read-back primitive decode: .Uuid and .Text for UUID
/// columns, .Hlc and .Int for HLC columns, .Timestamp and .Int for
/// date columns.
pub(crate) fn node_from_row(row: &StorageRow) -> Result<Node, LocusKitError> {
    let id = uuid_value_of("id", row.get("id"))?;
    let parent_id = opt_uuid_value_of(row.get("parent_id"));
    let depth = i64_value_of(row.get("depth"));
    let lifecycle = i64_value_of(row.get("lifecycle"));
    let created_hlc = hlc_value_of("created_hlc", row.get("created_hlc"))?;
    let tombstoned_hlc = opt_hlc_value_of(row.get("tombstoned_hlc"));
    let tombstoned_at = opt_i64_value_of(row.get("tombstoned_at"));
    let created_at = i64_value_of(row.get("created_at"));
    let updated_at = i64_value_of(row.get("updated_at"));

    Ok(Node {
        id,
        parent_id,
        display_name: string_value_of(row.get("display_name")),
        lookup_name: string_value_of(row.get("lookup_name")),
        depth: depth as i32,
        lifecycle: lifecycle as i32,
        created_hlc,
        tombstoned_hlc,
        tombstoned_at,
        merkle_root: opt_merkle_root_value_of(row.get("merkle_root")),
        created_at,
        updated_at,
        ext: opt_string_value_of(row.get("ext")),
    })
}

// ---------------------------------------------------------------------------
// Value extraction helpers
// ---------------------------------------------------------------------------

fn string_value_of(v: Option<&TypedValue>) -> String {
    match v {
        Some(TypedValue::Text(s)) => s.clone(),
        Some(TypedValue::Uuid(u)) => u.to_string(),
        _ => String::new(),
    }
}

fn opt_string_value_of(v: Option<&TypedValue>) -> Option<String> {
    match v {
        Some(TypedValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

/// Decode a nullable BLOB column into a MerkleRoot.
fn opt_merkle_root_value_of(v: Option<&TypedValue>) -> Option<MerkleRoot> {
    match v {
        Some(TypedValue::Blob(data)) if data.len() == 32 => {
            let mut bytes = [0u8; 32];
            bytes.copy_from_slice(data);
            Some(MerkleRoot::new(bytes))
        }
        _ => None,
    }
}

fn i64_value_of(v: Option<&TypedValue>) -> i64 {
    match v {
        Some(TypedValue::Int(i))
        | Some(TypedValue::Bitmap(i))
        | Some(TypedValue::Timestamp(i)) => *i,
        _ => 0,
    }
}

fn opt_i64_value_of(v: Option<&TypedValue>) -> Option<i64> {
    match v {
        Some(TypedValue::Int(i))
        | Some(TypedValue::Bitmap(i))
        | Some(TypedValue::Timestamp(i)) => Some(*i),
        _ => None,
    }
}

/// Decode a required UUID column. Handles .Uuid (direct) and .Text
/// (SQLite read-back).
fn uuid_value_of(column: &str, v: Option<&TypedValue>) -> Result<Uuid, LocusKitError> {
    match v {
        Some(TypedValue::Uuid(u)) => Ok(*u),
        Some(TypedValue::Text(s)) => Uuid::parse_str(s).map_err(|_| {
            LocusKitError::CorruptStoredValue {
                table: T_NODES.to_string(),
                column: column.to_string(),
                stored_text: s.clone(),
            }
        }),
        _ => Err(LocusKitError::CorruptStoredValue {
            table: T_NODES.to_string(),
            column: column.to_string(),
            stored_text: format!("{:?}", v),
        }),
    }
}

/// Decode an optional UUID column.
fn opt_uuid_value_of(v: Option<&TypedValue>) -> Option<Uuid> {
    match v {
        Some(TypedValue::Uuid(u)) => Some(*u),
        Some(TypedValue::Text(s)) => Uuid::parse_str(s).ok(),
        _ => None,
    }
}

/// Decode a required HLC column. Handles .Hlc (direct) and .Int
/// (SQLite read-back of packed HLC).
fn hlc_value_of(column: &str, v: Option<&TypedValue>) -> Result<HLC, LocusKitError> {
    match v {
        Some(TypedValue::Hlc(h)) => Ok(*h),
        Some(TypedValue::Int(i)) => Ok(HLC::from_packed(*i as u64)),
        _ => Err(LocusKitError::CorruptStoredValue {
            table: T_NODES.to_string(),
            column: column.to_string(),
            stored_text: format!("{:?}", v),
        }),
    }
}

/// Decode an optional HLC column.
fn opt_hlc_value_of(v: Option<&TypedValue>) -> Option<HLC> {
    match v {
        Some(TypedValue::Hlc(h)) => Some(*h),
        Some(TypedValue::Int(i)) => Some(HLC::from_packed(*i as u64)),
        _ => None,
    }
}
