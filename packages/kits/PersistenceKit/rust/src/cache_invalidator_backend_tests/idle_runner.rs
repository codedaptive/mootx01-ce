// codechi:test zit
//! B-14 wiring tests: an idle invalidator makes no wake-ups (F-5).

use super::support_backends::{cache_on, fixture, IDLE_WINDOW, Backend};
use super::support_rows::{items_schema, await_condition};
use super::support_rounds::{hot_tier, foreign_write_round};

/// An idle `CacheInvalidatorRunner` makes no wake-ups. Once its first blocking
/// receive has begun, the loop-pass count must not move over `IDLE_WINDOW` of
/// real time.
///
/// The rest of the runner's contract is checked before the idle assertion in
/// the same test. One foreign-write round still
/// evicts with no sleep, and `close()` stops the thread while the storage is alive.
/// The idle count is taken before the round, so the round's own wake-up is not
/// counted as idle.
fn idle_runner_makes_no_wake_ups(backend: Backend) {
    let fx = fixture(backend, cache_on());
    fx.storage.open(&items_schema()).expect("open items");
    let probe = fx
        .storage
        .invalidator_probe()
        .expect("caching enabled: an invalidator runs");
    await_condition(
        &format!("{backend:?}: the runner makes its first loop pass"),
        || probe.loop_passes() >= 1,
    );

    let before = probe.loop_passes();
    std::thread::sleep(IDLE_WINDOW);
    let idle_passes = probe.loop_passes() - before;

    let what = format!("{backend:?}, idle runner");
    let rows = fx.storage.row_store();
    let base = fx.storage.base_rows();
    let hot = hot_tier(&probe, &what);
    foreign_write_round(&*rows, &*base, &probe, &hot, 0, &what);

    fx.storage.close().expect("close");
    await_condition(
        &format!("{backend:?}: the invalidator thread exits on close"),
        || probe.has_exited(),
    );

    assert_eq!(
        idle_passes, 0,
        "{backend:?}: an idle invalidator makes no wake-ups, but it made {idle_passes} \
         loop passes in {IDLE_WINDOW:?} with no change to deliver"
    );
}

// ─────────────────────────────────────────────────────────────────
// Idle runner makes no wake-ups (F-5); the one test that lets real time pass
// ─────────────────────────────────────────────────────────────────

/// F-5, SQLite: an idle invalidator makes no wake-ups over
/// `IDLE_WINDOW`. The same test proves that a change still evicts with no sleep
/// and that `close()` stops the thread.
#[test]
fn r14_idle_runner_makes_no_wake_ups_sqlite() {
    idle_runner_makes_no_wake_ups(Backend::Sqlite);
}

/// F-5, InMemory: the same idle-window proof as the SQLite case.
#[test]
fn r14_idle_runner_makes_no_wake_ups_inmemory() {
    idle_runner_makes_no_wake_ups(Backend::InMemory);
}
