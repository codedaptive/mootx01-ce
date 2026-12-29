//! `DerivationStoreError`: the derivation store's error.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DerivationStoreError {
    Invalid(String),
    Collision(String),
    SourceChanged,
    Storage(String),
}

impl std::fmt::Display for DerivationStoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(detail) => write!(f, "invalid derivation: {detail}"),
            Self::Collision(detail) => write!(f, "derivation collision: {detail}"),
            Self::SourceChanged => f.write_str("derivation source changed"),
            Self::Storage(reason) => write!(f, "derivation store storage failure: {reason}"),
        }
    }
}
impl std::error::Error for DerivationStoreError {}
