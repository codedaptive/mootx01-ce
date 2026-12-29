// codechi:test zit
use std::sync::Arc;
use convergence_kit::{FederationRelay, FederationSyncEngine, LocalIdentity, Relay, SyncEngine};
use uuid::Uuid;

use super::relays::ThrowingRelay;
use super::support::{
    drain_observers, make_pair, make_storage, manifest, outbox_count, push_until_nonzero, row_note,
    wait_for_outbox, wait_for_queued_note, write_row,
};

// ---- DUR-1: Durability across engine reopen ----------------------------------

/// Outbox entries written before disable() survive to the next enable() and
/// are delivered by the subsequent push().
#[test]
fn dur1_outbox_entries_survive_disable_enable_cycle() {
    let storage_a = make_storage();
    let storage_b = make_storage();
    let relay = Arc::new(FederationRelay::new()) as Arc<dyn Relay>;
    let (mut engine_a, mut engine_b) =
        make_pair(relay.clone(), storage_a.clone(), storage_b.clone());

    // Write on A without pushing — observer populates the durable outbox.
    let row_id = Uuid::new_v4();
    write_row(&storage_a, row_id, "before-reopen");
    wait_for_outbox(&storage_a, 1);
    let count_before_disable = outbox_count(&storage_a);
    assert!(count_before_disable >= 1, "outbox must have an entry after the write");

    // Disable A — the durable outbox must NOT be cleared.
    engine_a.disable().unwrap();
    let count_after_disable = outbox_count(&storage_a);
    assert_eq!(
        count_after_disable, count_before_disable,
        "disable() must NOT clear the durable _fed_outbox (DUR-1)"
    );

    // Reload: new engine instance on the same storage.
    let id_a2 = Arc::new(LocalIdentity::generate());
    let mut engine_a2 = FederationSyncEngine::new(id_a2, relay.clone());
    engine_a2.enable(manifest(), storage_a.clone()).unwrap();
    let family = convergence_kit::HyperplaneFamilySpec::new(0xABCD_5678u64);
    engine_a2.pair(&engine_b, family).unwrap();
    engine_b.pair(&engine_a2, family).unwrap();

    // Push on the reloaded engine — surviving outbox entry must be delivered.
    let pushed = push_until_nonzero(&mut engine_a2);
    assert!(pushed >= 1, "reloaded engine must deliver the surviving outbox entry (DUR-1)");

    engine_b.pull().unwrap();
    assert_eq!(
        row_note(&storage_b, row_id).as_deref(), Some("before-reopen"),
        "peer B must receive the record that survived engine reopen"
    );

    // Outbox must be empty after confirmed push.
    assert_eq!(outbox_count(&storage_a), 0, "outbox must be empty after confirmed push");

    engine_a2.disable().unwrap();
    engine_b.disable().unwrap();
}

// ---- DUR-2: Push-failure retains outbox entries -----------------------------

/// When relay.send_to returns Err, push() must NOT confirm (delete) outbox
/// entries — they remain for the next push cycle's retry.
#[test]
fn dur2_push_failure_retains_outbox_entries() {
    let storage_a = make_storage();
    let storage_b = make_storage();
    let throwing_relay = Arc::new(ThrowingRelay) as Arc<dyn Relay>;
    let (mut engine_a, mut engine_b) =
        make_pair(throwing_relay.clone(), storage_a.clone(), storage_b.clone());

    // Write on A — observer populates the durable outbox.
    let row_id = Uuid::new_v4();
    write_row(&storage_a, row_id, "retry-me");
    wait_for_outbox(&storage_a, 1);
    let count_before = outbox_count(&storage_a);
    assert!(count_before >= 1, "outbox must be populated before the failing push");

    // Relay errors retain entries but still complete the push; no peer accepted.
    let receipt = engine_a.push().expect("relay failures are handled internally (DUR-2)");
    assert_eq!(receipt.pushed, 0, "no accepted send counts as zero pushed records");

    // Entries must still be in the outbox — confirm is NOT called on send_to failure.
    let count_after = outbox_count(&storage_a);
    assert_eq!(
        count_after, count_before,
        "outbox entries must survive a push-failure (retain-on-failure DUR-2)"
    );

    // Repair: disable A (outbox survives), re-enable with a working relay.
    engine_a.disable().unwrap();
    engine_b.disable().unwrap();

    let working_relay = Arc::new(FederationRelay::new()) as Arc<dyn Relay>;
    let id_a2 = Arc::new(LocalIdentity::generate());
    let id_b2 = Arc::new(LocalIdentity::generate());
    let mut engine_a2 = FederationSyncEngine::new(id_a2, working_relay.clone());
    let mut engine_b2 = FederationSyncEngine::new(id_b2, working_relay.clone());
    engine_a2.enable(manifest(), storage_a.clone()).unwrap();
    engine_b2.enable(manifest(), storage_b.clone()).unwrap();
    let family = convergence_kit::HyperplaneFamilySpec::new(0xDEAD_BEEFu64);
    engine_a2.pair(&engine_b2, family).unwrap();
    engine_b2.pair(&engine_a2, family).unwrap();

    let recovered = push_until_nonzero(&mut engine_a2);
    assert!(recovered >= 1, "retained entries must deliver on retry with working relay");
    engine_b2.pull().unwrap();
    assert_eq!(
        row_note(&storage_b, row_id).as_deref(), Some("retry-me"),
        "the retained entry must reach peer B after relay repair"
    );

    engine_a2.disable().unwrap();
    engine_b2.disable().unwrap();
}

// ---- DUR-3: Coalescing -------------------------------------------------------

/// Two writes to the same (table, row_key) must collapse to a single outbox
/// entry (the newer-HLC one). Peer B receives the latest value only.
#[test]
fn dur3_two_writes_same_row_coalesce_to_one_outbox_entry() {
    let storage_a = make_storage();
    let storage_b = make_storage();
    let relay = Arc::new(FederationRelay::new()) as Arc<dyn Relay>;
    let (mut engine_a, mut engine_b) =
        make_pair(relay, storage_a.clone(), storage_b.clone());

    let row_id = Uuid::new_v4();
    // Two writes to the same row. The engine's HLC generator mints a strictly
    // higher HLC for the second write, so coalescing keeps v2.
    write_row(&storage_a, row_id, "v1");
    write_row(&storage_a, row_id, "v2");

    // The table's one observer worker handles v1 before v2, so once v2 is
    // queued both writes have been handled.
    wait_for_queued_note(&storage_a, "v2");

    let count = outbox_count(&storage_a);
    assert_eq!(
        count, 1,
        "two writes to the same (table, row_key) must coalesce to one outbox entry (DUR-3)"
    );

    // Push and verify B receives the coalesced (newest) value.
    let pushed = engine_a.push().unwrap().pushed;
    assert!(pushed >= 1, "one coalesced entry must be pushed");
    engine_b.pull().unwrap();
    assert_eq!(
        row_note(&storage_b, row_id).as_deref(), Some("v2"),
        "coalesced entry must carry the newest value (v2) to peer B"
    );

    engine_a.disable().unwrap();
    engine_b.disable().unwrap();
}

// ---- DUR-4: Drain-on-enable --------------------------------------------------

/// Outbox entries survive disable(); enable() finds them and logs the count
/// (drain-on-enable advisory). The host is responsible for triggering push().
#[test]
fn dur4_leftover_entries_survive_disable_and_visible_after_enable() {
    let storage_a = make_storage();
    let storage_b = make_storage();
    let relay = Arc::new(FederationRelay::new()) as Arc<dyn Relay>;
    let (mut engine_a, mut engine_b) =
        make_pair(relay.clone(), storage_a.clone(), storage_b.clone());

    // Write without pushing — entries accumulate in the outbox.
    let row_id = Uuid::new_v4();
    write_row(&storage_a, row_id, "leftover");
    wait_for_outbox(&storage_a, 1);

    // Disable A — entries must remain (durable leave-in-place).
    engine_a.disable().unwrap();
    let count_after_disable = outbox_count(&storage_a);
    assert!(
        count_after_disable >= 1,
        "outbox entries must persist through disable() — drain-on-enable requires them (DUR-4)"
    );

    // Re-enable on the same storage. enable() logs the leftover count but
    // does NOT consume them (host triggers push() separately).
    let id_a2 = Arc::new(LocalIdentity::generate());
    let mut engine_a2 = FederationSyncEngine::new(id_a2, relay.clone());
    engine_a2.enable(manifest(), storage_a.clone()).unwrap();
    let count_after_enable = outbox_count(&storage_a);
    assert_eq!(
        count_after_enable, count_after_disable,
        "enable() must NOT consume outbox entries — host triggers push() separately (DUR-4)"
    );

    // Re-pair and push to drain the leftovers.
    let family = convergence_kit::HyperplaneFamilySpec::new(0xFEED_CAFEu64);
    engine_a2.pair(&engine_b, family).unwrap();
    engine_b.pair(&engine_a2, family).unwrap();
    let pushed = push_until_nonzero(&mut engine_a2);
    assert!(pushed >= 1, "push() must drain leftover entries after re-enable");
    engine_b.pull().unwrap();
    assert_eq!(
        row_note(&storage_b, row_id).as_deref(), Some("leftover"),
        "leftover entry must be delivered after drain-on-enable push cycle"
    );

    engine_a2.disable().unwrap();
    engine_b.disable().unwrap();
}

// ---- DUR-5: Echo suppressed after reload ------------------------------------

/// B's outbox stays empty when B receives inbound records (echo suppression,
/// I-10, via the `SyncApply` origin). This invariant holds even
/// after B is disabled and re-enabled on the same storage.
#[test]
fn dur5_echo_suppressed_after_engine_reload() {
    let storage_a = make_storage();
    let storage_b = make_storage();
    let relay = Arc::new(FederationRelay::new()) as Arc<dyn Relay>;
    let (mut engine_a, mut engine_b) =
        make_pair(relay.clone(), storage_a.clone(), storage_b.clone());

    // A writes and pushes to B. B's inbound apply writes with the SyncApply
    // origin, so the observer does not enqueue it into B's outbox.
    let row_id = Uuid::new_v4();
    write_row(&storage_a, row_id, "echo-check");
    let pushed = push_until_nonzero(&mut engine_a);
    assert!(pushed >= 1);
    engine_b.pull().unwrap();
    drain_observers(&storage_b);
    assert_eq!(
        outbox_count(&storage_b), 0,
        "inbound apply must not populate B's outbox (echo suppression I-10, DUR-5)"
    );

    // Reload B: disable + re-enable on the same storage (durable outbox stays
    // empty because B never produced outbound records).
    engine_b.disable().unwrap();
    let id_b2 = Arc::new(LocalIdentity::generate());
    let mut engine_b2 = FederationSyncEngine::new(id_b2, relay.clone());
    engine_b2.enable(manifest(), storage_b.clone()).unwrap();
    assert_eq!(
        outbox_count(&storage_b), 0,
        "B's outbox must remain empty after reload — no outbound records were produced (DUR-5)"
    );

    // Re-pair and push another record from A → B. B's outbox must stay empty.
    let family = convergence_kit::HyperplaneFamilySpec::new(0xEC50_1234u64);
    engine_a.pair(&engine_b2, family).unwrap();
    engine_b2.pair(&engine_a, family).unwrap();
    write_row(&storage_a, row_id, "echo-check-v2");
    let pushed2 = push_until_nonzero(&mut engine_a);
    assert!(pushed2 >= 1);
    engine_b2.pull().unwrap();
    drain_observers(&storage_b);
    assert_eq!(
        outbox_count(&storage_b), 0,
        "echo suppression must hold after B engine reload — `pulling` flag fires at observe time (DUR-5)"
    );

    // A's outbox must be empty (entries pushed + confirmed).
    assert_eq!(outbox_count(&storage_a), 0, "A's outbox must be empty after confirmed pushes");

    engine_a.disable().unwrap();
    engine_b2.disable().unwrap();
}
