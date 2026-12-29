//! The test-only cipher-status seam and the function that installs it.

#[cfg(test)]
thread_local! {
    /// Presents a status without querying SQLite, including the no-codec result
    /// after SQLCipher's failed first initialization, which must refuse.
    /// The outer `None` uses the live query; `Some(None)` presents NULL or no row.
    pub(crate) static CIPHER_STATUS_OVERRIDE: std::cell::RefCell<Option<Option<String>>> =
        const { std::cell::RefCell::new(None) };
}

/// Runs `body` with `status` replacing the cipher-status query, so tests can
/// exercise refusal of keying that leaves no codec (SQLCipher's failed first
/// initialization). Restores the previous thread-local override on return or unwind,
/// including nested uses.
#[cfg(test)]
pub(crate) fn with_cipher_status_override<T>(status: Option<String>, body: impl FnOnce() -> T) -> T {
    /// Restores the prior simulated status even when the no-codec refusal test unwinds.
    struct Restore(Option<Option<String>>);

    impl Drop for Restore {
        fn drop(&mut self) {
            let previous = self.0.take();
            CIPHER_STATUS_OVERRIDE.with(|cell| *cell.borrow_mut() = previous);
        }
    }

    let previous = CIPHER_STATUS_OVERRIDE.with(|cell| cell.replace(Some(status)));
    let _restore = Restore(previous);
    body()
}
