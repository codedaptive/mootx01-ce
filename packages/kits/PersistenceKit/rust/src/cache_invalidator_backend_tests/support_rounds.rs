//! The foreign-write round the B-14 wiring tests share, and the hot-tier waits it needs.

use super::support_backends::{ROUNDS, Seams};
use super::support_rows::{row, id_predicate, val, await_condition, await_read};
use crate::cache_invalidator::InvalidatorProbe;
use crate::caching_row_store::CachingRowStore;
use crate::row_store::RowStore;
use std::sync::Arc;
use uuid::Uuid;

/// The hot tier behind `probe`: the `CachingRowStore` that `row_store()` hands
/// out. The probe holds a `Weak` to it, so this is the cache the warm reads land
/// in.
pub(super) fn hot_tier(probe: &InvalidatorProbe, what: &str) -> Arc<CachingRowStore> {
    probe
        .caching_row_store()
        .unwrap_or_else(|| panic!("{what}: caching enabled: the hot tier is reachable"))
}

/// Waits until the runner has applied the `items` change that seeded row `id`.
/// The runner applies changes in arrival order, and `last_applied` is recorded
/// after the eviction each change triggers. So once this returns, the seed's
/// eviction has run and no earlier change is still pending. A warm read taken
/// now stays warm until the next change. Without this wait the runner can evict
/// the freshly warmed row after the precondition check (F-7).
pub(super) fn await_seed_applied(probe: &InvalidatorProbe, id: Uuid, what: &str) {
    await_condition(
        &format!("{what}: the invalidator applies the seed change for row {id}"),
        || probe.last_applied() == Some(("items".to_string(), Some(id))),
    );
}

/// One foreign-write round on a fresh row (F-7). It seeds the row through `rows`
/// and waits until the invalidator has applied that seed change, so no pending
/// eviction can race the warm read. It then warms the row and asserts the hot
/// tier holds it before the foreign write: a round whose warm read was never
/// cached would prove nothing. Then it updates the row through `base` with no
/// sleep and no yield, and waits on the read.
pub(super) fn foreign_write_round(
    rows: &dyn RowStore,
    base: &dyn RowStore,
    probe: &InvalidatorProbe,
    hot: &CachingRowStore,
    round: usize,
    what: &str,
) {
    let id = Uuid::new_v4();
    let before = format!("round-{round}-before");
    let after = format!("round-{round}-after");
    rows.insert("items", row(id, &before)).expect("seed row");
    await_seed_applied(probe, id, &format!("{what}, round {round}"));
    assert_eq!(
        val(rows, id).as_deref(),
        Some(before.as_str()),
        "{what}: the warm read sees the seeded value in round {round}"
    );
    assert!(
        hot.is_cached("items", id),
        "{what}: row {id} is not in the hot tier before the foreign write in round {round}; \
         the warm read did not cache it, so the eviction below would prove nothing"
    );
    let changed = base
        .update("items", row(id, &after), &id_predicate(id))
        .expect("foreign write through the base store");
    assert_eq!(changed, 1, "{what}: the foreign write changes one row in round {round}");
    await_read(rows, id, &after, &format!("{what}, round {round}"));
}

/// The B-14 proof, shared by the SQLite and InMemory cases. Each round warms a
/// fresh row in the hot tier through `row_store()`, then updates it through
/// `base_rows()` with no sleep and no yield. The base store does not pass
/// through the `CachingRowStore`, so the write-path invalidation (B-13) cannot
/// evict the warm entry. The cached read must return the new value on its own.
pub(super) fn foreign_write_rounds(storage: &dyn Seams, what: &str) {
    let rows = storage.row_store();
    let base = storage.base_rows();
    let probe = storage
        .invalidator_probe()
        .expect("caching enabled: an invalidator runs");
    let hot = hot_tier(&probe, what);
    for round in 0..ROUNDS {
        foreign_write_round(&*rows, &*base, &probe, &hot, round, what);
    }
}
