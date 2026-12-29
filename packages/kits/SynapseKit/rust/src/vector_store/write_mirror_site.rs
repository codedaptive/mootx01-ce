//! `WriteMirrorSite`: the test-only write interleave sites.

/// Test-only write interleaves under SPEC B-13h: a routed upsert or begun
/// delete before its table commit, or a committed payload before its mirror.
#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum WriteMirrorSite {
    /// In `upsert_vector_row`, after the generation routing has released the
    /// state lock and before the table commit, so the next `add_payload`,
    /// `add_vectors` row or `write_container_vectors` row stops there. The
    /// write's commit can then land inside an exact float-index build, which
    /// holds the lock from its table read to its install. The gate-7 install
    /// guard test (`hnsw_install_guard_tests.rs`) stops here to land that
    /// commit inside the build window.
    Routed,
    /// In `delete_and_tombstone`, after durable mutation admission releases
    /// the state lock and before the table delete. The delete can commit
    /// inside an exact build, then drop its installed lane after the lock releases.
    DeleteBegun,
    /// In `add_payload` and the `add_payloads` mirror path, after the table
    /// commit, with no lock held, before the mirror.
    Committed,
}
