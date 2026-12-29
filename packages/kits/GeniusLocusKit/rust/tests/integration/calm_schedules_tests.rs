use std::sync::Arc;

use corpus_kit::encoder::EncoderError;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use crate::span_encoder_lane_support::{capture_drawer, EstateStores, ScriptedSpanEncoder, NOW};

const KIND: DutyKind = DutyKind::SpanEncode;

fn failing_encoder(coord: &mut EstateCoordinator, handle: &EstateHandle) {
    coord.install_span_encoder_for_testing(handle, Arc::new(ScriptedSpanEncoder::failing(EncoderError::InferenceFailed("x".into()))));
}

/// An estate whose span encoder fails every drawer, with one drawer owed and one job queued at `NOW`.
fn failing_estate(stores: &EstateStores) -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    failing_encoder(&mut coord, &handle);
    capture_drawer(&coord, &handle);
    assert!(coord.enqueue_duty(&handle, KIND, NOW).expect("enqueue"), "the owed drawer queues a job");
    (coord, handle)
}

fn claimed_and_paid(coord: &mut EstateCoordinator, handle: &EstateHandle, now: i64) -> (usize, usize) {
    let report = coord.drain_duty(handle, KIND, now).expect("drain");
    (report.jobs_run, report.units_paid)
}

#[test]
fn rule1_change_gated_queue() {
    let stores = EstateStores::new();
    let (mut coord, handle) = failing_estate(&stores);
    let drained = claimed_and_paid(&mut coord, &handle, NOW);
    let unchanged = coord.enqueue_duty(&handle, KIND, NOW + 1_000).expect("enqueue unchanged");
    capture_drawer(&coord, &handle);
    let changed = coord.enqueue_duty(&handle, KIND, NOW + 1_000).expect("enqueue after a capture");
    let rows: [(&str, bool); 3] = [
        ("the drain claimed one job and paid nothing", drained == (1, 0)),
        ("nothing changed: no job is queued", !unchanged),
        ("a capture changed the estate: a job is queued", changed),
    ];
    for (row, holds) in rows {
        assert!(holds, "{row}");
    }
    coord.close(&handle).expect("close");
}

#[test]
fn rule2_no_progress_backs_off() {
    let stores = EstateStores::new();
    let (mut coord, handle) = failing_estate(&stores);
    let first = claimed_and_paid(&mut coord, &handle, NOW);
    let mut rows = vec![
        ("first pass claimed and paid nothing", first == (1, 0)),
        ("refused at t + 59 s", !coord.enqueue_duty(&handle, KIND, NOW + 59_000).expect("t+59")),
        ("accepted at t + 60 s", coord.enqueue_duty(&handle, KIND, NOW + 60_000).expect("t+60")),
    ];
    let t2 = NOW + 60_000;
    let second = claimed_and_paid(&mut coord, &handle, t2);
    rows.push(("second pass claimed and paid nothing", second == (1, 0)));
    rows.push(("refused at t2 + 119 s", !coord.enqueue_duty(&handle, KIND, t2 + 119_000).expect("t2+119")));
    rows.push(("accepted at t2 + 120 s", coord.enqueue_duty(&handle, KIND, t2 + 120_000).expect("t2+120")));
    let t3 = t2 + 120_000;
    let third = claimed_and_paid(&mut coord, &handle, t3);
    rows.push(("third pass claimed and paid nothing", third == (1, 0)));
    rows.push(("refused at t3 + 1 s while backing off", !coord.enqueue_duty(&handle, KIND, t3 + 1_000).expect("t3+1")));
    failing_encoder(&mut coord, &handle);
    rows.push(("an encoder registration resets the back-off", coord.enqueue_duty(&handle, KIND, t3 + 1_000).expect("after registration")));
    for (row, holds) in rows {
        assert!(holds, "{row}");
    }
    coord.close(&handle).expect("close");
}

/// A drain of an estate with one owed drawer, a live encoder and one job queued at `queued_at`, after the
/// foreground ticket `ticket` did what it does; returns the jobs the drain ran.
fn idle_drain(queued_at: i64, ticket: impl FnOnce(&EstateCoordinator) -> Option<genius_locus_kit::ForegroundTicket>, drain_at: &[i64]) -> Vec<usize> {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    coord.install_span_encoder_for_testing(&handle, Arc::new(ScriptedSpanEncoder::live()));
    capture_drawer(&coord, &handle);
    assert!(coord.enqueue_duty(&handle, KIND, queued_at).expect("enqueue"), "the owed drawer queues a job");
    let held = ticket(&coord);
    let runs = drain_at.iter().map(|&at| coord.drain_duty(&handle, KIND, at).expect("drain").jobs_run).collect();
    drop(held);
    coord.close(&handle).expect("close");
    runs
}

#[test]
fn rule3_idle_start() {
    let t0 = NOW;
    let rows: [(&str, Vec<usize>, Vec<usize>); 3] = [
        ("left at t0: stands down at t0 + 29 s, runs at t0 + 30 s",
            idle_drain(t0, |coord| { coord.foreground_gate().enter().leave(t0); None }, &[t0 + 29_000, t0 + 30_000]), vec![0, 1]),
        ("queued at q, left at q + 595 s: runs at q + 600 s",
            idle_drain(t0, |coord| { coord.foreground_gate().enter().leave(t0 + 595_000); None }, &[t0 + 600_000]), vec![1]),
        ("a held ticket stands down past 600 s",
            idle_drain(t0, |coord| Some(coord.foreground_gate().enter()), &[t0 + 700_000]), vec![0]),
    ];
    for (row, runs, expected) in rows {
        assert_eq!(runs, expected, "{row}");
    }
}

#[test]
fn rule4_no_count_on_unchanged_estate() {
    let stores = EstateStores::new();
    let (mut coord, handle) = failing_estate(&stores);
    assert_eq!(claimed_and_paid(&mut coord, &handle, NOW), (1, 0), "the drain claimed one job and paid nothing");
    let before = coord.duty_census(&handle).expect("census after the settle");
    let queued = coord.enqueue_duty(&handle, KIND, NOW + 1_000).expect("enqueue unchanged");
    let after = coord.duty_census(&handle).expect("census after the enqueue");
    let rows: [(&str, bool); 4] = [
        ("no job is queued", !queued),
        ("the reading is the drain's", after.readings.get(&KIND) == before.readings.get(&KIND)),
        ("the cursor did not move", after.cursor == before.cursor),
        ("the dirty set is unchanged", after.dirty == before.dirty),
    ];
    for (row, holds) in rows {
        assert!(holds, "{row}");
    }
    coord.close(&handle).expect("close");
}
