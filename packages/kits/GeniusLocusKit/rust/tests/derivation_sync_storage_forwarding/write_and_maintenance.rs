// codechi:test rit
// The merge, WAL checkpoint, maintenance and write-bracket forwards: each
// reaches the recording base with the caller's arguments.

use std::sync::atomic::{AtomicUsize, Ordering};

use persistence_kit::maintenance::MaintenanceProgress;
use persistence_kit::*;

use super::support::{recording, COPY_ITEMS, RECORDED_CHECKPOINT, RECORDED_RECLAIMABLE_BYTES};

#[test]
fn merge_shard_reaches_the_base() {
    let (base, wrapper) = recording();
    // InMemory has no file to attach: the base's own refusal comes back.
    match wrapper.merge_shard("/nonexistent/shard.sqlite", &[COPY_ITEMS.to_string()]) {
        Err(StorageError::FeatureGated { feature }) => assert_eq!(feature, "mergeShard"),
        other => panic!("expected the base's FeatureGated, got {other:?}"),
    }
    assert_eq!(base.calls(), vec!["merge_shard /nonexistent/shard.sqlite 1".to_string()],
        "the merge reached the base with the caller's shard and copy statements");
}

#[test]
fn checkpoint_wal_is_the_bases_answer() {
    for (mode, expected_call) in [
        (WalCheckpointMode::Passive, "checkpoint_wal Passive"),
        (WalCheckpointMode::Truncate, "checkpoint_wal Truncate"),
    ] {
        let (base, wrapper) = recording();
        assert_eq!(wrapper.checkpoint_wal(mode), Ok(RECORDED_CHECKPOINT), "{mode:?}: the base's checkpoint result");
        assert_eq!(base.calls(), vec![expected_call.to_string()], "{mode:?}: the base is called once with the mode");
    }
}

#[test]
fn estimated_reclaimable_bytes_is_the_bases_answer() {
    let (base, wrapper) = recording();
    assert_eq!(wrapper.estimated_reclaimable_bytes().expect("estimate"), RECORDED_RECLAIMABLE_BYTES,
        "the wrapper returns the base's estimate, not the trait default 0");
    assert_eq!(base.calls(), vec!["estimated_reclaimable_bytes".to_string()]);
}

#[test]
fn perform_maintenance_is_the_bases_pass_with_the_callers_probes() {
    let (base, wrapper) = recording();
    let probes = AtomicUsize::new(0);
    let progress = |_: MaintenanceProgress| {};
    let should_cancel = || { probes.fetch_add(1, Ordering::SeqCst); false };
    let report = wrapper.perform_maintenance(Some(&progress), Some(&should_cancel)).expect("maintenance");
    assert_eq!(report.backend, "recording", "the wrapper returns the base's report, not the trait default's \"unsupported\"");
    assert_eq!(probes.load(Ordering::SeqCst), 1, "the caller's cancel probe reached the base");
    assert_eq!(base.calls(), vec!["perform_maintenance progress=true cancel=Some(false)".to_string()]);
}

/// Both checkpoint brackets reach the base through the same recording double.
#[test]
fn both_checkpoint_brackets_reach_the_base_and_run_the_block_once() {
    let (base, wrapper) = recording();
    let mut runs = 0;
    wrapper.with_bulk_writes(&mut || { runs += 1; Ok(()) }).unwrap();
    wrapper.with_deferred_checkpoints(4096, &mut || { runs += 1; Ok(()) }).unwrap();
    assert_eq!(runs, 2, "each block ran once");
    assert_eq!(base.calls(), vec![
        "with_bulk_writes".to_string(),
        "with_deferred_checkpoints 4096".to_string(),
    ], "both brackets reached the base");
}

/// The caller's relaxed-durability options reach the base; without the forward
/// the trait default drops them and the base records the plain `with_bulk_writes`.
#[test]
fn with_bulk_writes_options_reaches_the_base_with_the_callers_options() {
    let (base, wrapper) = recording();
    let mut runs = 0;
    wrapper.with_bulk_writes_options(BulkWriteOptions::RELAXED_DURABILITY, &mut || { runs += 1; Ok(()) }).unwrap();
    assert_eq!(runs, 1, "the block ran once");
    assert_eq!(base.calls(), vec!["with_bulk_writes_options relaxes_durability=true".to_string()],
        "the bracket reached the base with the caller's options");
}

/// The caller's index names reach the base; without the forward the trait
/// default runs the block with the indices kept and the base records nothing.
#[test]
fn with_indices_dropped_reaches_the_base_with_the_callers_names() {
    let (base, wrapper) = recording();
    let mut runs = 0;
    wrapper.with_indices_dropped(&["idx_a", "idx_b"], &mut || { runs += 1; Ok(()) }).unwrap();
    assert_eq!(runs, 1, "the block ran once");
    assert_eq!(base.calls(), vec!["with_indices_dropped idx_a,idx_b".to_string()],
        "the window reached the base with the caller's names");
}
