//! Which thread a row call runs on: the commit worker's thread name and
//! `on_worker`, which the shadow mutation rig's `Tap` uses to log whether the
//! commit worker made each call. Copied from
//! tests/shadow_mutation_transaction_tests/fixtures.rs for the reason support.rs
//! states.

/// The name of the store's commit worker thread.
const WORKER_THREAD: &str = "synapse-commits";

pub(crate) fn on_worker() -> bool {
    std::thread::current().name() == Some(WORKER_THREAD)
}
