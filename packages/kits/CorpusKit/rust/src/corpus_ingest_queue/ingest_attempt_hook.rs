// ingest_attempt_hook.rs: `INGEST_ATTEMPT_HOOK`, the unit-test preparation probe slot.

use super::*;

#[cfg(test)]
thread_local! {
    // A thread-local preparation probe observes the actual encode/import fast paths without
    // selecting the transient-failure hook's serial branch. Explicit test drains own this thread;
    // peer-held leases keep the background workers from racing it.
    pub(super) static INGEST_ATTEMPT_HOOK: std::cell::RefCell<Option<Box<dyn Fn(&str) -> CorpusKitResult<()>>>> =
        std::cell::RefCell::new(None);
}
