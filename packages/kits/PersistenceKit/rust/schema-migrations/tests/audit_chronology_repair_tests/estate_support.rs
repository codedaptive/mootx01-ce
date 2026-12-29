use persistence_kit::audit_log::AuditEvent;
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::Storage;
use substrate_types::hlc::HLC;
use uuid::Uuid;
use crate::historical_fixtures;

use super::probe_support::{covering, integrity, literal_entries, mismatches};
use super::row_support::{at, event_at};
use super::support::{INDEXES, audit_schema, copy_historical_fixture, raw, storage_at};

pub(super) fn assert_cursor_pages(storage: &SqliteStorage, seeded: &[Seeded]) {
    let expected = chronological(seeded);
    assert!(expected.windows(2).all(|w| w[0].1 != w[1].1), "cursor pages need distinct HLCs");
    let audit = storage.audit_log();
    let page1 = audit.iterate(None, None, 2).expect("page 1");
    let page2 = audit.iterate(Some(page1.last().unwrap().hlc), None, 2).expect("page 2");
    let page3 = audit.iterate(Some(page2.last().unwrap().hlc), None, 2).expect("page 3");
    let paged: Vec<(Uuid, HLC)> = page1.iter().chain(&page2).chain(&page3).map(|e| (e.event_id, e.hlc)).collect();
    assert_eq!(paged, expected, "cursor pages chain with no gap or repeat");
}

pub(super) struct Seeded {
    pub(super) event: Uuid,
    pub(super) row: Uuid,
    pub(super) hlc: HLC,
}

fn chronological(seeded: &[Seeded]) -> Vec<(Uuid, HLC)> {
    let mut expected: Vec<(Uuid, HLC)> = seeded.iter().map(|s| (s.event, s.hlc)).collect();
    expected.sort_by_key(|(_, h)| (h.physical_time, h.logical_count, h.node_id));
    expected
}

pub(super) fn assert_reads_back(storage: &SqliteStorage, seeded: &[Seeded]) {
    let audit = storage.audit_log();
    let read: Vec<(Uuid, HLC)> = audit
        .iterate(None, None, 1000)
        .expect("global read")
        .iter()
        .map(|e| (e.event_id, e.hlc))
        .collect();
    let hlcs: Vec<HLC> = read.iter().map(|(_, h)| *h).collect();
    assert!(hlcs.windows(2).all(|w| w[0] <= w[1]), "global read in HLC order: {hlcs:?}");
    let mut got = read;
    got.sort_by_key(|(event, _)| *event);
    let mut want: Vec<(Uuid, HLC)> = seeded.iter().map(|s| (s.event, s.hlc)).collect();
    want.sort_by_key(|(event, _)| *event);
    assert_eq!(got, want, "global read returns exactly the seeded events");

    for s in seeded {
        let events = audit.events_for_row(s.row).expect("row read");
        assert_eq!(events.iter().map(|e| e.hlc).collect::<Vec<_>>(), vec![s.hlc], "events for row {}", s.row);
    }
}

pub(super) fn assert_chronology_healthy(path: &str) {
    let conn = raw(path);
    assert_eq!(integrity(&conn), "ok", "integrity_check after the repair");
    for (index, columns) in INDEXES {
        assert!(covering(&conn, index, columns), "{index} must be a covering projection");
        assert_eq!(literal_entries(&conn, index), 0, "{index} holds no literal entries");
        assert_eq!(mismatches(&conn, index, columns), 0, "{index} must match the table");
    }
}

pub(super) fn historical_estate(path: &str) -> Vec<Seeded> {
    drop(copy_historical_fixture(path, "HIST_RUST"));
    fixture_seeded("HIST_RUST", &[
        at(1_000_000_000, 0, 1), at(1_000_000_001, 2, -1), at(0, 4, 0),
        at(1_790_000_000_000, 7, 1), at(0, 65_535, 127), at(0, 0, 0),
    ])
}

pub(super) fn fixture_seeded(variant: &str, hlcs: &[HLC]) -> Vec<Seeded> {
    let number = historical_fixtures::variant_number(variant);
    hlcs.iter().enumerate().map(|(index, &hlc)| {
        let role = u32::try_from(index + 1).expect("fixture role fits u32");
        Seeded {
            event: historical_fixtures::event_id(number, role),
            row: historical_fixtures::row_id(number, role),
            hlc,
        }
    }).collect()
}

pub(super) fn healthy_estate(path: &str) -> Vec<Seeded> {
    let storage = storage_at(path);
    storage.open(&audit_schema()).expect("ordinary open of a fresh estate");
    let events: Vec<AuditEvent> = [at(1_790_000_000_000, 7, 1), at(0, 9, 3), at(0, 0, 0)]
        .into_iter()
        .map(event_at)
        .collect();
    let seeded = events.iter().map(|e| Seeded { event: e.event_id, row: e.row_id, hlc: e.hlc }).collect();
    storage.audit_log().append_batch(events).expect("append the healthy events");
    raw(path).execute("DELETE FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'", []).unwrap();
    seeded
}
