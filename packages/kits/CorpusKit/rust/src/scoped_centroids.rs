//! Additive, span-weighted container folds over one stored encoder space.

mod centroid_contribution;
mod container_centroid;
mod container_centroid_error;
mod container_centroid_fold;
mod incremental_centroid;
mod source_set_digest;

pub use centroid_contribution::CentroidContribution;
pub use container_centroid::ContainerCentroid;
pub use container_centroid_error::ContainerCentroidError;
pub use container_centroid_fold::ContainerCentroidFold;
pub use incremental_centroid::IncrementalCentroid;
pub use source_set_digest::SourceSetDigest;
