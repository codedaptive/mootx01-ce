// signal_read/signal_read_error.rs — SignalReadError, why a signal read failed.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignalReadError {
    InvalidMode(String), InvalidLimit(usize), InvalidBudget(usize), EmptyQuery, UnsupportedFilter,
    Underlying(String),
    /// The container-centroid fold lost its fenced checkpoint commit: a concurrent fold (a
    /// span-encode drain folding a sibling drawer) changed a lane row between this fold's read
    /// and its commit. Nothing was committed and the estate is marked owed a rebuild. The fold
    /// re-reads on every call, so a caller may retry it.
    CentroidCommitLost,
}
impl std::fmt::Display for SignalReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidMode(mode) => write!(f, "invalid signal mode: {mode}"),
            Self::InvalidLimit(limit) => write!(f, "invalid signal limit: {limit}"),
            Self::InvalidBudget(budget) => write!(f, "invalid signal budget: {budget}"),
            Self::EmptyQuery => f.write_str("empty signal query"),
            Self::UnsupportedFilter => f.write_str("unsupported signal filter"),
            Self::Underlying(reason) => write!(f, "signal read failed: {reason}"),
            Self::CentroidCommitLost => {
                f.write_str("container centroid commit lost to a concurrent fold; retry")
            }
        }
    }
}
impl std::error::Error for SignalReadError {}
