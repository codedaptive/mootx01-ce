use crate::fingerprint256::Fingerprint256;

/// Typed audit value. Fields can be bitmaps (u64), strings,
/// fingerprints, or integers. Absence is `None` at the AuditEntry
/// level (the capture / retract boundary), not a variant here.
///
/// Wire format (under `serde-support`): externally-tagged
/// single-key object with camelCase variant names. Examples:
///
///   {"bitmap": 42}
///   {"string": "hello"}
///   {"fingerprint": {"block0": 1, ...}}
///   {"integer": -1}
#[cfg_attr(feature = "serde-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde-support", serde(rename_all = "camelCase"))]
#[derive(Debug, Clone, PartialEq)]
pub enum AuditValue {
    /// Bitmap column value.
    Bitmap(u64),
    /// Text value.
    String(String),
    /// 256-bit fingerprint value.
    Fingerprint(Fingerprint256),
    /// Signed integer value.
    Integer(i64),
}
