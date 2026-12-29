use std::fmt;

/// Why a catalog estate is not retired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReclaimRefusal {
    /// The estate holds the named item, which the product did not seed.
    UserContent(String),
    /// The estate could not be opened or read, for the given reason.
    Unreadable(String),
}

impl fmt::Display for ReclaimRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UserContent(what) => write!(f, "the catalog estate holds {what}"),
            Self::Unreadable(detail) => write!(f, "the catalog estate could not be read: {detail}"),
        }
    }
}
