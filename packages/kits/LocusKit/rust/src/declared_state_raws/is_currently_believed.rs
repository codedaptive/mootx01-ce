use super::{contains, CURRENTLY_BELIEVED};

/// True when a row with this raw is currently believed (Cluster A). Every
/// "live" reader calls this. An undeclared raw is not believed, which is the
/// accessor's `.rejected` reading.
pub(crate) fn is_currently_believed(raw: i64) -> bool {
    contains(raw, CURRENTLY_BELIEVED)
}
