// qid_closure/data_version.rs — data_version, the pinned edge artifact's version.

use super::graph;

/// The pinned-artifact version string (`"version"` field of the bundled
/// graph), or `"0.0.0-unavailable"` when the artifact failed to load.
pub fn data_version() -> &'static str {
    graph().map(|g| g.version.as_str()).unwrap_or("0.0.0-unavailable")
}
