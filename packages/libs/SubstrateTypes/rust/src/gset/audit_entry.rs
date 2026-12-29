use crate::hlc::HLC;
use crate::row::RowId;

use super::{AuditValue, AuditVerb};

/// One immutable entry in the audit log.
///
/// `id` is the entry's 32-byte content hash (spec §5.3). The producer
/// supplies it and this crate stores it as given. Two replicas producing
/// the same logical mutation carry the same id, and the G-Set
/// deduplicates on it.
#[cfg_attr(feature = "serde-support", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq)]
pub struct AuditEntry {
    /// Content hash identifying this entry; the G-Set dedupe key.
    pub id: [u8; 32],
    /// Hybrid logical clock stamp, the primary ordering key before the entry id.
    pub hlc: HLC,
    /// Mutation kind.
    pub verb: AuditVerb,
    /// Row the mutation applies to.
    #[cfg_attr(feature = "serde-support",
               serde(rename = "rowID", with = "row_id_uuid"))]
    pub row_id: RowId,
    /// Dotted path of the field changed, e.g. "adjective.state".
    #[cfg_attr(feature = "serde-support", serde(rename = "fieldPath"))]
    pub field_path: String,            // e.g. "adjective.state"
    /// Value before the mutation, if any. `None` is omitted from JSON; explicit null decodes to `None`.
    #[cfg_attr(feature = "serde-support",
               serde(rename = "beforeValue", default, skip_serializing_if = "Option::is_none"))]
    pub before_value: Option<AuditValue>,
    /// Value after the mutation, if any. `None` is omitted from JSON; explicit null decodes to `None`.
    #[cfg_attr(feature = "serde-support",
               serde(rename = "afterValue", default, skip_serializing_if = "Option::is_none"))]
    pub after_value: Option<AuditValue>,
    /// Origin of the mutation, if recorded.
    #[cfg_attr(feature = "serde-support",
               serde(rename = "originRowID", with = "row_id_uuid_option",
                     skip_serializing_if = "Option::is_none", default))]
    pub origin_row_id: Option<RowId>,
}

// RowId UUID-string serde helpers
//
// The wire form is an UPPERCASE hyphenated UUID string (e.g.
// "550E8400-E29B-41D4-A716-446655440000"). RowId(u128) from row.rs is
// attached via `#[serde(with = "row_id_uuid")]` on every AuditEntry
// field that carries a RowId.
//
// The inner u128 is treated as 16 big-endian bytes and formatted and
// parsed in the 8-4-4-4-12 hex layout, uppercase on output.

#[cfg(feature = "serde-support")]
mod row_id_uuid {
    use super::RowId;
    use serde::{Deserialize, Deserializer, Serializer};

    /// Serialize a RowId as an uppercase hyphenated 8-4-4-4-12 UUID string.
    pub fn serialize<S: Serializer>(id: &RowId, s: S) -> Result<S::Ok, S::Error> {
        let b = id.0.to_be_bytes();
        let uuid_str = format!(
            "{:02X}{:02X}{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
            b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15],
        );
        s.serialize_str(&uuid_str)
    }

    /// Deserialize a RowId from the UUID string form (see `parse_uuid`).
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<RowId, D::Error> {
        let s = String::deserialize(d)?;
        parse_uuid(&s).map_err(serde::de::Error::custom)
    }

    /// Parse exactly 36 ASCII bytes in 8-4-4-4-12 form, accepting either hex case.
    pub(super) fn parse_uuid(s: &str) -> Result<RowId, String> {
        let id = crate::snapshot_id::SnapshotId::from_uuid_string(s)
            .map_err(|error| error.to_string())?;
        Ok(RowId(u128::from_be_bytes(*id.bytes())))
    }
}

#[cfg(feature = "serde-support")]
mod row_id_uuid_option {
    use super::RowId;
    use serde::{Deserialize, Deserializer, Serializer};

    /// Serialize an optional RowId. `None` goes through `serialize_none`.
    pub fn serialize<S: Serializer>(id: &Option<RowId>, s: S) -> Result<S::Ok, S::Error> {
        match id {
            Some(v) => super::row_id_uuid::serialize(v, s),
            None => s.serialize_none(),
        }
    }

    /// Deserialize an optional RowId. A null value maps to `None`.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<RowId>, D::Error> {
        let opt = Option::<String>::deserialize(d)?;
        match opt {
            Some(s) => Ok(Some(
                super::row_id_uuid::parse_uuid(&s).map_err(serde::de::Error::custom)?,
            )),
            None => Ok(None),
        }
    }
}
