use std::cell::Cell;

use super::topology_rows::TopologyRows;
use super::topology_snapshot_outcome::TopologySnapshotOutcome;
use super::topology_snapshot_window_gate::topology_snapshot_window_gate;
use super::topology_test_fixtures::empty_tree;
use super::topology_window_state::TopologyWindowState;

#[test]
fn topology_snapshot_window_gate_cases() {
    use TopologySnapshotOutcome::{ReadFailed, WriteFailed, Written};

    let cases = [
        ("unchanged", Some("new"), Some(96_400.0), true, Written("updated".into()), 0, 0, Some("previous"), Some("new"), Some(96_400.0)),
        ("moved inside window", Some("old"), Some(96_400.0), true, Written("updated".into()), 0, 0, Some("previous"), Some("old"), Some(96_400.0)),
        ("moved after window", Some("old"), Some(78_399.0), true, Written("updated".into()), 1, 1, Some("updated"), Some("new"), Some(100_000.0)),
        ("first run", None, None, true, Written("updated".into()), 1, 1, Some("updated"), Some("new"), Some(100_000.0)),
        ("reads ok, write fails", Some("old"), Some(78_399.0), true, WriteFailed, 1, 1, Some("previous"), Some("old"), Some(100_000.0)),
        ("read fails in compute", Some("old"), Some(78_399.0), true, ReadFailed, 1, 1, Some("previous"), Some("old"), Some(78_399.0)),
        ("read returns none", Some("old"), Some(78_399.0), false, ReadFailed, 1, 0, Some("previous"), Some("old"), Some(78_399.0)),
    ];

    for (label, initial_signature, initial_read, rows_available, outcome, expected_reads, expected_computes, expected_result, expected_signature, expected_read) in cases {
        let mut state = TopologyWindowState {
            signature: initial_signature.map(str::to_owned),
            read_secs: initial_read,
        };
        let reads = Cell::new(0);
        let computes = Cell::new(0);
        let result = topology_snapshot_window_gate(
            100_000.0,
            21_600_000,
            Some("previous".into()),
            &mut state,
            "new".into(),
            || -> Option<TopologyRows> {
                reads.set(reads.get() + 1);
                rows_available.then(|| (Vec::new(), Vec::new(), Vec::new(), empty_tree()))
            },
            |_, previous| {
                computes.set(computes.get() + 1);
                assert_eq!(previous.as_deref(), Some("previous"), "{label}: compute input");
                outcome
            },
        );
        assert_eq!(reads.get(), expected_reads, "{label}: reads");
        assert_eq!(computes.get(), expected_computes, "{label}: computes");
        assert_eq!(result.as_deref(), expected_result, "{label}: result");
        assert_eq!(state.signature.as_deref(), expected_signature, "{label}: signature");
        assert_eq!(state.read_secs, expected_read, "{label}: last read");
    }
}

#[test]
fn topology_snapshot_window_gate_write_failure_retries_after_window() {
    let mut state = TopologyWindowState {
        signature: Some("old".into()),
        read_secs: Some(78_399.0),
    };
    let first = topology_snapshot_window_gate(
        100_000.0,
        21_600_000,
        Some("previous".into()),
        &mut state,
        "new".into(),
        || Some((Vec::new(), Vec::new(), Vec::new(), empty_tree())),
        |_, _| TopologySnapshotOutcome::WriteFailed,
    );

    let reads = Cell::new(0);
    let second = topology_snapshot_window_gate(
        100_300.0,
        21_600_000,
        first,
        &mut state,
        "newer".into(),
        || {
            reads.set(reads.get() + 1);
            Some((Vec::new(), Vec::new(), Vec::new(), empty_tree()))
        },
        |_, _| TopologySnapshotOutcome::Written("unexpected".into()),
    );
    assert_eq!(reads.get(), 0);
    assert_eq!(second.as_deref(), Some("previous"));
    assert_eq!(state.signature.as_deref(), Some("old"));
    assert_eq!(state.read_secs, Some(100_000.0));

    let computes = Cell::new(0);
    let third = topology_snapshot_window_gate(
        121_600.0,
        21_600_000,
        second,
        &mut state,
        "newer".into(),
        || {
            reads.set(reads.get() + 1);
            Some((Vec::new(), Vec::new(), Vec::new(), empty_tree()))
        },
        |_, previous| {
            computes.set(computes.get() + 1);
            assert_eq!(previous.as_deref(), Some("previous"));
            TopologySnapshotOutcome::Written("updated".into())
        },
    );
    assert_eq!(reads.get(), 1);
    assert_eq!(computes.get(), 1);
    assert_eq!(third.as_deref(), Some("updated"));
    assert_eq!(state.signature.as_deref(), Some("newer"));
    assert_eq!(state.read_secs, Some(121_600.0));
}

#[test]
fn topology_snapshot_window_gate_write_failure_without_fingerprint_holds_window() {
    let mut state = TopologyWindowState::default();
    let reads = Cell::new(0);
    let counted_rows = || -> Option<TopologyRows> {
        reads.set(reads.get() + 1);
        Some((Vec::new(), Vec::new(), Vec::new(), empty_tree()))
    };

    let first = topology_snapshot_window_gate(
        100_000.0,
        21_600_000,
        None,
        &mut state,
        "new".into(),
        &counted_rows,
        |_, _| TopologySnapshotOutcome::WriteFailed,
    );
    assert_eq!(reads.replace(0), 1, "call 1: reads");
    assert_eq!(first, None, "call 1: result");
    assert_eq!(state.signature, None, "call 1: signature");
    assert_eq!(state.read_secs, Some(100_000.0), "call 1: last read");

    let second = topology_snapshot_window_gate(
        100_300.0,
        21_600_000,
        first,
        &mut state,
        "newer".into(),
        &counted_rows,
        |_, _| TopologySnapshotOutcome::Written("unexpected".into()),
    );
    assert_eq!(reads.replace(0), 0, "call 2: reads");
    assert_eq!(second, None, "call 2: result");
    assert_eq!(state.signature, None, "call 2: signature");
    assert_eq!(state.read_secs, Some(100_000.0), "call 2: last read");

    let third = topology_snapshot_window_gate(
        121_600.0,
        21_600_000,
        second,
        &mut state,
        "newer".into(),
        &counted_rows,
        |_, previous| {
            assert_eq!(previous, None, "call 3: compute input");
            TopologySnapshotOutcome::Written("updated".into())
        },
    );
    assert_eq!(reads.replace(0), 1, "call 3: reads");
    assert_eq!(third.as_deref(), Some("updated"), "call 3: result");
    assert_eq!(state.signature.as_deref(), Some("newer"), "call 3: signature");
    assert_eq!(state.read_secs, Some(121_600.0), "call 3: last read");
}
