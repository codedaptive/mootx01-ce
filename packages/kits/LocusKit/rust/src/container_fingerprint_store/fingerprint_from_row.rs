use super::*;

pub(super) fn fingerprint_from_row(row: &StorageRow) -> ContainerFingerprint {
    ContainerFingerprint {
        adjective: i64_value_of(row.get("adjectiveOR")),
        operational: i64_value_of(row.get("operationalOR")),
        provenance: i64_value_of(row.get("provenanceOR")),
        // A pre-migration row has no operationalAND value and reads as -1, the AND identity.
        operational_and: i64_or_minus_one(row.get("operationalAND")),
    }
}

fn i64_value_of(v: Option<&TypedValue>) -> i64 {
    match v {
        Some(TypedValue::Bitmap(i)) => *i,
        Some(TypedValue::Int(i)) => *i,
        _ => 0,
    }
}

/// Read an i64 bitmap value, defaulting to -1 (AND identity) when the column is
/// absent, as on a row from before the operationalAND migration.
fn i64_or_minus_one(v: Option<&TypedValue>) -> i64 {
    match v {
        Some(TypedValue::Bitmap(i)) => *i,
        Some(TypedValue::Int(i)) => *i,
        _ => -1,
    }
}
