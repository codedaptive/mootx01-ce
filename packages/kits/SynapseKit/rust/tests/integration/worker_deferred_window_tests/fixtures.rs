//! Payload and caller-table fixtures, and the worker park and tick probes these cases share.

use super::*;

// MARK: - Fixtures

/// Deterministic binary engram for index i, spread across all four blocks.
pub(super) fn engram(i: usize) -> Engram {
    let u = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    Engram::new(u, u ^ 0xFFFF_0000_FFFF_0000, (u << 1) | 1, !u)
}

fn input(model: &str, item: &str, engram_index: usize) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: item.to_string(),
        vector_index: 0,
        payload: VectorPayload::from_engram(&engram(engram_index)),
        model_id: model.to_string(),
        model_version: "1.0.0".to_string(),
        filed_at_ms: FILED_AT,
    }
}

/// `count` binary rows `<prefix>-<i>` storing engrams `seed + i`.
pub(super) fn inputs(model: &str, prefix: &str, seed: usize, count: usize) -> Vec<VectorPayloadInput> {
    (0..count).map(|i| input(model, &format!("{prefix}-{i}"), seed + i)).collect()
}

/// The caller's own table: a token row the caller compares and advances inside the boundary.
pub(super) fn caller_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "ShadowMutationTransactionTestKit",
        1,
        vec![TableDeclaration::new(
            CALLER_TABLE,
            vec![ColumnDeclaration::text("name"), ColumnDeclaration::int("value")],
            vec!["name".to_string()],
        )],
    )
}

pub(super) fn on_worker() -> bool {
    std::thread::current().name() == Some(WORKER_THREAD)
}

// MARK: - Tests

pub(super) fn park_worker(rig: &Rig) -> Arc<Barrier> {
    rig.publish_base(MODEL, "base", 1_700, 2);
    rig.gate.hold();
    let entered = Arc::new(AtomicBool::new(false));
    let release = Arc::new(Barrier::new(2));
    let (entered_tx, entered_rx) = channel();
    rig.store.set_commit_worker_entry_hold_for_testing(Some(Arc::new({
        let release = release.clone();
        move || {
            if !entered.swap(true, Ordering::SeqCst) {
                entered_tx.send(()).expect("signal worker entry");
                release.wait();
            }
        }
    })));
    rig.stage_committed(&inputs(MODEL, "foreign", 1_710, 1));
    rig.gate.release();
    entered_rx.recv_timeout(Duration::from_secs(10)).expect("worker held before admission");
    release
}

pub(super) fn tick_receiver(rig: &Rig) -> Receiver<()> {
    let (tx, rx) = channel();
    rig.store.set_commit_worker_tick_probe_for_testing(Some(Arc::new(move || {
        let _ = tx.send(());
    })));
    rx
}
