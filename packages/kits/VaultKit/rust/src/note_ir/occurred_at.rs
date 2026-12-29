use serde::{Deserialize, Serialize};

/// An ISO8601 instant marking when a note's content *occurred* or was
/// authored in the world — distinct from substrate capture time.
///
/// Serialized as the ISO8601 string itself (not a `SystemTime`) so the
/// boundary is language-neutral. The string format is the substrate's
/// canonical timestamp text, `YYYY-MM-DDTHH:MM:SS.fffZ`, so the same instant
/// round-trips identically through the substrate's date columns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OccurredAt {
    /// The instant as an ISO8601 string in LocusKit's canonical format,
    /// e.g. `"2024-03-04T05:06:07.000Z"`.
    pub iso8601: String,
}
