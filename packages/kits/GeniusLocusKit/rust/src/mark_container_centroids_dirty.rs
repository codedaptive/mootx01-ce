//! The container-centroid refresh marker's dirty write, shared by the coordinator and the
//! centroid fold's resources.
mod dirty_marker_raced;
#[allow(clippy::module_inception)]
mod mark_container_centroids_dirty;

pub(crate) use mark_container_centroids_dirty::mark_container_centroids_dirty;
