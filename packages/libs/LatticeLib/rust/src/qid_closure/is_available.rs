// qid_closure/is_available.rs — is_available, whether the bundled edge graph loaded.

use super::graph;

/// True when the bundled edge graph loaded and the surface is ready.
pub fn is_available() -> bool {
    graph().is_some()
}
