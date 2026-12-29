//! The centroid-fold callback type the encode rider calls after the
//! fingerprint lane write.

/// Folds a drain unit's drawers into the container centroids at an instant.
pub(crate) type CentroidFold = std::sync::Arc<dyn Fn(&[String], i64) -> Result<(), String> + Send + Sync>;
