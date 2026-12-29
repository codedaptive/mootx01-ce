//! Inherent impl of `TemporalBasis`: canonical bytes, overlap and malformed checks.

use super::TemporalBasis;

impl TemporalBasis {
    pub fn canonical_bytes(&self) -> String {
        match self {
            Self::Point { epoch_seconds } => format!("t:pt:{epoch_seconds}"),
            Self::Interval { from, to } => format!("t:iv:{from}:{to}"),
            Self::Unknown => "t:unknown".to_string(),
        }
    }

    /// Closed-interval overlap; `None` when either side is unknown.
    pub fn overlaps(&self, other: &Self) -> Option<bool> {
        let range = |b: &Self| match b {
            Self::Point { epoch_seconds } => Some((*epoch_seconds, *epoch_seconds)),
            Self::Interval { from, to } => Some((*from, *to)),
            Self::Unknown => None,
        };
        let a = range(self)?;
        let b = range(other)?;
        Some(a.0 <= b.1 && b.0 <= a.1)
    }

    pub fn is_malformed(&self) -> bool {
        matches!(self, Self::Interval { from, to } if from > to)
    }
}
