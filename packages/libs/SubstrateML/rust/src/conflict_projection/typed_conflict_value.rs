//! `TypedConflictValue`: a typed canonical value.

// ---------------------------------------------------------------------------
// Typed values
// ---------------------------------------------------------------------------

/// A typed canonical value (SUBSTRATEML_SPEC §5.27, Canonical serialization).
/// `canonical_bytes` is the identity
/// serialization, stable across implementations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypedConflictValue {
    Boolean(bool),
    Integer(i64),
    /// Exact decimal: integer mantissa + decimal scale. No floats.
    Decimal { mantissa: i64, scale: u8 },
    /// Whole seconds.
    Duration { seconds: i64 },
    Date { year: i32, month: u8, day: u8 },
    Instant(i64),
    Version(Vec<u32>),
    /// (rule_id, canonical token) — membership checked at normalize.
    EnumToken { rule_id: String, token: String },
    EntityId(String),
    /// Equality only; similarity never proves anything.
    NormalizedString(String),
}
