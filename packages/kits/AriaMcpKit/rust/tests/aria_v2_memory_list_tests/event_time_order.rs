// codechi:test zit
//! The listing is newest first by millisecond event time, ties fall to UUID
//! byte order, and paging across ties neither repeats nor skips a row.

use std::sync::{Arc, Mutex};

use aria_mcp::v2::memory_list::{
    MemoryListAuthorization, MemoryListProjection, MemoryListRequest, MemoryListService,
    MemoryListSnapshotRow,
};

use super::support::{row, snapshot, uuid, Provider, SharedProvider, ESTATE, NOW};

fn service_over(rows: Vec<MemoryListSnapshotRow>) -> MemoryListService<SharedProvider> {
    let provider = Arc::new(Provider {
        authorization: Mutex::new(MemoryListAuthorization {
            caller_binding: "caller-a".to_owned(), context_id: "context-a".to_owned(), policy_version: "policy-v1".to_owned(),
        }),
        snapshot: Mutex::new(snapshot(rows)),
    });
    MemoryListService::new(SharedProvider(provider), uuid(ESTATE))
}

fn timed_row(id: &str, event_time: i64) -> MemoryListSnapshotRow {
    MemoryListSnapshotRow { event_time, ..row(id, None) }
}

fn list_request(cursor: Option<String>, limit: usize) -> MemoryListRequest {
    MemoryListRequest {
        estate_id: None, wing: "Agentic Memory".to_owned(), room: None,
        filter: None, limit, cursor,
    }
}

fn memory_ids(memories: &[MemoryListProjection]) -> Vec<String> {
    memories.iter().map(|memory| memory["memory_id"].as_str().unwrap().to_owned()).collect()
}

/// The listing is newest first. The event-time order is not the UUID order,
/// so an id-ordered listing fails this test.
#[test]
fn list_orders_rows_by_event_time_descending() {
    let service = service_over(vec![
        timed_row("30000000-0000-4000-8000-000000000000", 2_000),
        timed_row("10000000-0000-4000-8000-000000000000", 1_000),
        timed_row("20000000-0000-4000-8000-000000000000", 3_000),
    ]);
    let page = service.list(list_request(None, 200), NOW).unwrap();
    assert_eq!(
        memory_ids(&page.memories),
        ["20000000-0000-4000-8000-000000000000", "30000000-0000-4000-8000-000000000000", "10000000-0000-4000-8000-000000000000"]
    );
    assert!(!page.has_more);
}

/// Rows that share an event time fall back to UUID byte order, ascending.
#[test]
fn list_breaks_event_time_ties_by_uuid_bytes_ascending() {
    let service = service_over(vec![
        timed_row("f0000000-0000-4000-8000-000000000000", 5_000),
        timed_row("10000000-0000-4000-8000-000000000000", 5_000),
        timed_row("80000000-0000-4000-8000-000000000000", 4_000),
    ]);
    let page = service.list(list_request(None, 200), NOW).unwrap();
    assert_eq!(
        memory_ids(&page.memories),
        ["10000000-0000-4000-8000-000000000000", "f0000000-0000-4000-8000-000000000000", "80000000-0000-4000-8000-000000000000"]
    );
}

/// Paging across a run of ties must neither repeat nor skip a row: the cursor
/// resumes after the last id of the previous page in the same order.
#[test]
fn list_pages_event_time_order_across_ties_without_repeats() {
    let service = service_over(vec![
        timed_row("50000000-0000-4000-8000-000000000000", 9_000),
        timed_row("60000000-0000-4000-8000-000000000000", 8_000),
        timed_row("20000000-0000-4000-8000-000000000000", 8_000),
        timed_row("40000000-0000-4000-8000-000000000000", 8_000),
        timed_row("10000000-0000-4000-8000-000000000000", 7_000),
    ]);
    let mut cursor = None;
    let mut pages = Vec::new();
    for _ in 0..5 {
        let page = service.list(list_request(cursor.take(), 2), NOW).unwrap();
        pages.push(memory_ids(&page.memories));
        if !page.has_more {
            break;
        }
        cursor = page.next_cursor;
    }
    assert_eq!(
        pages,
        vec![
            vec!["50000000-0000-4000-8000-000000000000", "20000000-0000-4000-8000-000000000000"],
            vec!["40000000-0000-4000-8000-000000000000", "60000000-0000-4000-8000-000000000000"],
            vec!["10000000-0000-4000-8000-000000000000"],
        ]
    );
}

/// The typed event time is milliseconds. These two rows share one second, so
/// an ordering on the second-precision projection string would tie them and
/// fall back to UUID order, which puts the earlier row first.
#[test]
fn list_orders_sub_second_event_times_by_milliseconds() {
    let service = service_over(vec![
        timed_row("10000000-0000-4000-8000-000000000000", 1_700_000_000_100),
        timed_row("20000000-0000-4000-8000-000000000000", 1_700_000_000_900),
    ]);
    let page = service.list(list_request(None, 200), NOW).unwrap();
    assert_eq!(
        memory_ids(&page.memories),
        ["20000000-0000-4000-8000-000000000000", "10000000-0000-4000-8000-000000000000"]
    );
}
