//! `ClassTokenPooling`: how a label span becomes one class feature row.
use serde::Deserialize;

/// How a label span becomes one class feature row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassTokenPooling {
    /// Select the label marker at the start of the span.
    First,
    /// Average every token in the label span, including the marker.
    Average,
}

/// String-only decoding of the exact pooling modes `first` and `average`.
impl<'de> Deserialize<'de> for ClassTokenPooling {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "first" => Ok(Self::First),
            "average" => Ok(Self::Average),
            _ => Err(serde::de::Error::unknown_variant(&value, &["first", "average"])),
        }
    }
}
