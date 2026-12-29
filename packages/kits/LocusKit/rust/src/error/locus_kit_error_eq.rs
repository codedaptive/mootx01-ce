use super::LocusKitError;

// `StorageError` is only `PartialEq` (`PoolExhausted` holds an f64); callers hold
// `LocusKitError` as `Eq`. Only a NaN pool timeout would break it.
impl Eq for LocusKitError {}
