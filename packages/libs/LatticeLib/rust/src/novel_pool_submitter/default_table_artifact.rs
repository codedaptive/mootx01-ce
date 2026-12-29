// novel_pool_submitter/default_table_artifact.rs — default_table_artifact, the writable table beside the pool directory.

use super::default_pool_dir;
use std::path::PathBuf;

/// Resolves the writable WordClassTable artifact the reducer merges into.
///
/// The SIBLING of the pool directory — `WordClassTable.json` in the pool dir's
/// parent (the `…/lattice/` root). This is the writable artifact `pool_reducer::reduce`
/// updates in place; it is NOT the read-only bundled table the runtime loads at
/// startup. The reducer cannot write into the bundled artifact, so the merged
/// table lands here for the next table load to consume (cookbook §1.3/§2.2: the
/// table is a pinned snapshot; the reducer produces the next snapshot).
///
/// Override the whole location with `LATTICE_POOL_DIR` (the artifact then sits
/// beside that dir).
pub fn default_table_artifact() -> PathBuf {
    let pool_dir = default_pool_dir();
    // `…/lattice/pool` → `…/lattice/WordClassTable.json`. `parent()` is None only
    // for a root path; fall back to the pool dir itself in that degenerate case.
    let parent = pool_dir.parent().map(PathBuf::from).unwrap_or(pool_dir);
    parent.join("WordClassTable.json")
}
