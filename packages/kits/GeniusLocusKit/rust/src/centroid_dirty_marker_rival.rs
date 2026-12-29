//! The rival write a test injects into the container-centroid dirty marker.

/// A rival write a test injects between the marker's read and its compare-and-swap
/// (`EstateCoordinator::force_centroid_dirty_marker_rivals_for_tests`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CentroidDirtyMarkerRival {
    /// Another dirty writer (a span-encode drain's failed fold) writes its own `dirty:<uuid>`.
    Dirty,
    /// A settle writes `clean`.
    Clean,
}
