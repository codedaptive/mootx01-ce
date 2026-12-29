// codechi:test zut
use super::support::*;

// --- recall traces: trace_limit / trace times / prune ---

/// The instant (epoch ms) of the direct trace inserts: later than the
/// fixture's 1.7e12 store instant.
const TRACE_NOW: i64 = 1_800_000_000_000;

#[test]
fn trace_limit_none_writes_zero_trace_rows() {
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);
    capture_n(&estate, 10);

    // trace_limit is None by default — no trace rows written.
    let frame = unconfirmed_frame();
    let stream = estate.recall(frame, 1_700_001_000);
    let _ = stream.collect_all();

    // recent_recall_traces over a wide window must be empty.
    let since = format_iso8601(1_700_000_000);
    let now = format_iso8601(1_700_002_000);
    let traces = estate.recent_recall_traces(&since, &now).unwrap();
    assert!(
        traces.is_empty(),
        "trace_limit None must write ZERO trace rows; got {}",
        traces.len()
    );
}

#[test]
fn trace_limit_five_writes_at_most_five_rows() {
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);
    capture_n(&estate, 20);

    let mut frame = unconfirmed_frame();
    frame.trace_limit = Some(5);
    let stream = estate.recall(frame, 1_700_001_000);
    let _ = stream.collect_all();

    let since = format_iso8601(1_700_000_000);
    let now = format_iso8601(1_700_002_000);
    let traces = estate.recent_recall_traces(&since, &now).unwrap();
    assert!(
        traces.len() <= 5,
        "trace_limit 5: expected <= 5 trace rows, got {}",
        traces.len()
    );
    assert!(!traces.is_empty(), "expected at least one trace row with trace_limit 5");
}

/// A row recalled at a window's edge second falls inside the window, on
/// both bounds, whatever form the caller writes the times in: the Estate
/// verbs compare in the millisecond form (`canonical_recall_time`), so a
/// whole-second `since` (`...:00Z`) must not sort after a row stored as
/// `...:00.000Z`.
#[test]
fn recall_trace_at_the_edge_second_falls_inside_the_window() {
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);
    let edge = "2026-10-05T17:22:00.000Z";
    let half = "2026-10-05T17:22:00.500Z";
    estate.insert_recall_traces_at(&[
        RecallTraceItem::new("t-edge", "drawer-A", edge, None, 0),
        // A whole-second write is stored in the millisecond form.
        RecallTraceItem::new("t-whole", "drawer-A", "2026-10-05T17:22:00Z", None, 0),
        RecallTraceItem::new("t-half", "drawer-B", half, None, 0),
    ], TRACE_NOW).unwrap();

    // Lower edge: a whole-second `since` at the edge second keeps all three.
    let lower = estate.recent_recall_traces("2026-10-05T17:22:00Z", "2026-10-05T17:23:00Z").unwrap();
    assert_eq!(lower.len(), 3, "since at the edge second: {lower:?}");
    // Upper edge: `now` at the edge second keeps the two rows at .000.
    let upper = estate.recent_recall_traces("2026-10-05T17:21:00Z", "2026-10-05T17:22:00Z").unwrap();
    let mut ids: Vec<&str> = upper.iter().map(|t| t.id.as_str()).collect();
    ids.sort();
    assert_eq!(ids, ["t-edge", "t-whole"], "now at the edge second");
    assert!(upper.iter().all(|t| t.recalled_at == edge), "{upper:?}");
    // Marking over the same edge window reaches both drawer-A rows.
    assert_eq!(estate.mark_recall_traces_used("drawer-A", "2026-10-05T17:22:00Z", "2026-10-05T17:22:00Z").unwrap(), 2);
    // A cutoff at the edge second deletes nothing at or after it.
    assert_eq!(estate.prune_recall_traces("2026-10-05T17:22:00Z").unwrap(), 0);
    assert_eq!(estate.prune_recall_traces("2026-10-05T17:22:00.501+00:00").unwrap(), 3);
}

/// The InMemory backend keeps the text it is given, so it shows the stored
/// form directly: every `recalled_at` is the millisecond form, and a bound
/// or time that is not RFC 3339 is refused with `InvalidContent`.
#[test]
fn recall_trace_times_are_stored_in_the_millisecond_form() {
    let estate = make_estate();
    estate.insert_recall_traces_at(&[
        RecallTraceItem::new("t-whole", "drawer-A", "2026-10-05T17:22:00Z", None, 0),
        RecallTraceItem::new("t-offset", "drawer-A", "2026-10-05T19:22:00.5+02:00", None, 0),
    ], TRACE_NOW).unwrap();
    let rows = estate.recent_recall_traces("0000-01-01T00:00:00Z", "9999-12-31T23:59:59Z").unwrap();
    let mut times: Vec<&str> = rows.iter().map(|t| t.recalled_at.as_str()).collect();
    times.sort();
    assert_eq!(times, ["2026-10-05T17:22:00.000Z", "2026-10-05T17:22:00.500Z"]);
    for bad in ["yesterday", "2026-10-05 17:22:00Z"] {
        assert!(matches!(estate.recent_recall_traces(bad, "2026-10-06T00:00:00Z"), Err(LocusKitError::InvalidContent(_))), "{bad}");
        assert!(matches!(estate.prune_recall_traces(bad), Err(LocusKitError::InvalidContent(_))), "{bad}");
        assert!(matches!(estate.mark_recall_traces_used("drawer-A", bad, bad), Err(LocusKitError::InvalidContent(_))), "{bad}");
        assert!(matches!(estate.insert_recall_traces_at(&[RecallTraceItem::new("t-bad", "drawer-A", bad, None, 0)], TRACE_NOW),
            Err(LocusKitError::InvalidContent(_))), "{bad}");
    }
}

#[test]
fn get_recall_trace_by_id() {
    let estate = make_estate();
    estate.insert_recall_traces_at(&[
        RecallTraceItem::new("t-known", "drawer-A", "2026-10-05T17:22:00.000Z", None, 0),
        RecallTraceItem::new("t-other", "drawer-B", "2026-10-05T17:23:00.000Z", None, 0),
    ], TRACE_NOW).unwrap();
    for (id, expected) in [
        ("t-known", Some(("t-known", "drawer-A", "2026-10-05T17:22:00.000Z"))),
        ("t-missing", None),
        ("", None),
    ] {
        let row = estate.get_recall_trace(id).unwrap_or_else(|e| panic!("row {id:?}: {e:?}"));
        let found = row.as_ref().map(|t| (t.id.as_str(), t.target.as_str(), t.recalled_at.as_str()));
        assert_eq!(found, expected, "row {id:?}");
    }
}

#[test]
fn prune_deletes_old_keeps_new() {
    let db = TempDb::new();
    let estate = make_sqlite_estate(&db);
    capture_n(&estate, 10);

    // Two recalls at distinct epoch-millisecond instants, each writing trace rows.
    let old_epoch = 1_700_001_000_000;
    let new_epoch = 1_700_005_000_000;
    let mut f1 = unconfirmed_frame();
    f1.trace_limit = Some(3);
    let _ = estate.recall(f1, old_epoch).collect_all();
    let mut f2 = unconfirmed_frame();
    f2.trace_limit = Some(3);
    let _ = estate.recall(f2, new_epoch).collect_all();

    // Cutoff between the two recall sessions: prune the old, keep the new.
    let cutoff = format_iso8601((old_epoch + new_epoch) / 2);
    let deleted = estate.prune_recall_traces(&cutoff).unwrap();
    assert!(deleted >= 1, "expected the old rows pruned; deleted {deleted}");

    // Surviving rows are all at or after the cutoff (the new session).
    let since = format_iso8601(1_700_000_000_000);
    let now = format_iso8601(1_700_006_000_000);
    let remaining = estate.recent_recall_traces(&since, &now).unwrap();
    assert!(!remaining.is_empty(), "the new session's rows must survive");
    let new_iso = format_iso8601(new_epoch);
    for t in &remaining {
        assert!(
            t.recalled_at >= cutoff,
            "surviving row {} predates cutoff {}",
            t.recalled_at,
            cutoff
        );
        assert_eq!(t.recalled_at, new_iso, "survivors are the new session");
    }
}
