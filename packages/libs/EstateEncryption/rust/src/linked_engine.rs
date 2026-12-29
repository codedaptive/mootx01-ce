//! The test-only engine the linked-engine seam presents, and the seam itself.

/// The engine the test seam presents to `check_linked_engine`. Fields are the two
/// values the live link would report: the `SQLITE_VERSION_NUMBER` and the
/// `PRAGMA cipher_version` text, where `None` is no row or NULL.
#[cfg(test)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LinkedEngine {
    pub(crate) version_number: i32,
    pub(crate) cipher_version: Option<String>,
}

#[cfg(test)]
thread_local! {
    /// The seam. `Some` only while `with_linked_engine_override` runs on this thread.
    /// Thread-local, so parallel tests cannot see one another's override.
    pub(crate) static LINKED_ENGINE_OVERRIDE: std::cell::RefCell<Option<LinkedEngine>> =
        std::cell::RefCell::new(None);
}
