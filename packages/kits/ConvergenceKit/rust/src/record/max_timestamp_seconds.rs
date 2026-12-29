// Binary64 represents every integer through 2^53 exactly; both wire ports
// therefore share this inclusive epoch-seconds bound.
pub(super) const MAX_TIMESTAMP_SECONDS: u64 = 1 << 53;
