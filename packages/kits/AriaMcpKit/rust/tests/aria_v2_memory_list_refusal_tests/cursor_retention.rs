// codechi:test zit
use std::sync::{Arc, Mutex};

use aria_mcp::v2::memory_list::{
    MemoryListAuthorization, MemoryListError, MemoryListPage, MemoryListService, CURSOR_MAX_PER_AUTHORIZATION,
    CURSOR_MAX_SERIALIZED_BYTES, CURSOR_MAX_SERVER_WIDE, CURSOR_TTL_MILLIS,
};

use super::support::{authorization, request, row, service, snapshot, Fake, ESTATE, FIRST, NOW, SECOND};

fn two_row_service() -> (MemoryListService<Fake>, Arc<Mutex<MemoryListAuthorization>>) {
    service(snapshot(ESTATE, vec![row(FIRST), row(SECOND)]))
}

fn first_cursor(service: &MemoryListService<Fake>, now: i64) -> String {
    service.list(request("Agentic Memory", None), now).expect("first page").next_cursor.expect("a cursor")
}

fn resume(service: &MemoryListService<Fake>, cursor: &str, now: i64) -> Result<MemoryListPage, MemoryListError> {
    service.list(request("Agentic Memory", Some(cursor)), now)
}

/// Cursors expire at an absolute time from their creation, however recently
/// used. Past the per-authorization (32) and server-wide (256) counts, and past
/// the aggregate byte cap (16 MiB), the least recently used cursor is evicted:
/// each case reads the oldest-inserted cursor just before the overflow, so a
/// first-in-first-out store evicts the wrong one. A single cursor larger than
/// the byte cap is refused.
#[test]
fn cursor_expiry_and_retention_caps_use_absolute_ttl_then_lru() {
    let (service, _) = two_row_service();
    let cursor = first_cursor(&service, NOW);
    assert!(resume(&service, &cursor, NOW + CURSOR_TTL_MILLIS - 1).is_ok(), "a cursor is usable before its TTL");
    let expired = resume(&service, &cursor, NOW + CURSOR_TTL_MILLIS).expect_err("expired at the absolute TTL");
    assert_eq!(expired.code, "cursor_expired", "use does not extend the TTL");

    // Per authorization: 32 cursors, the oldest read, then a 33rd.
    let (service, _) = two_row_service();
    let cursors: Vec<String> =
        (0..CURSOR_MAX_PER_AUTHORIZATION as i64).map(|index| first_cursor(&service, NOW + index)).collect();
    assert!(resume(&service, &cursors[0], NOW + 100).is_ok(), "reading the oldest cursor makes it most recent");
    let newest = first_cursor(&service, NOW + 101);
    let evicted = resume(&service, &cursors[1], NOW + 1_000).expect_err("the 33rd cursor evicts the least recently used");
    assert_eq!(evicted.code, "cursor_expired");
    assert!(resume(&service, &cursors[0], NOW + 1_000).is_ok(), "the recently read oldest cursor is retained");
    assert!(resume(&service, &cursors[2], NOW + 1_000).is_ok(), "the next least recently used cursor is retained");
    assert!(resume(&service, &newest, NOW + 1_000).is_ok(), "the new cursor is retained");

    // Server-wide: 256 cursors under distinct authorizations, the oldest read, then a 257th.
    let (service, auth) = two_row_service();
    let as_context = |index: usize| *auth.lock().unwrap() = authorization(&format!("context-{index}"));
    let cursors: Vec<String> = (0..CURSOR_MAX_SERVER_WIDE)
        .map(|index| {
            as_context(index);
            first_cursor(&service, NOW + index as i64)
        })
        .collect();
    as_context(0);
    assert!(resume(&service, &cursors[0], NOW + 500).is_ok(), "reading the oldest cursor makes it most recent");
    as_context(CURSOR_MAX_SERVER_WIDE);
    let newest = first_cursor(&service, NOW + 501);
    as_context(1);
    let evicted = resume(&service, &cursors[1], NOW + 1_000).expect_err("the 257th cursor evicts the least recently used");
    assert_eq!(evicted.code, "cursor_expired");
    as_context(0);
    assert!(resume(&service, &cursors[0], NOW + 1_000).is_ok(), "the recently read oldest cursor is retained");
    as_context(2);
    assert!(resume(&service, &cursors[2], NOW + 1_000).is_ok(), "the next least recently used cursor is retained");
    as_context(CURSOR_MAX_SERVER_WIDE);
    assert!(resume(&service, &newest, NOW + 1_000).is_ok(), "the new cursor is retained");

    // Aggregate bytes: three cursors of about 6 MiB each exceed 16 MiB together.
    let (service, _) = two_row_service();
    let wings: Vec<String> = ['a', 'b', 'c'].iter().map(|c| c.to_string().repeat(6 * 1024 * 1024)).collect();
    let open = |wing: &str, now: i64| {
        service.list(request(wing, None), now).expect("first page").next_cursor.expect("a cursor")
    };
    let read = |wing: &str, cursor: &str, now: i64| service.list(request(wing, Some(cursor)), now);
    let oldest = open(&wings[0], NOW);
    let middle = open(&wings[1], NOW + 1);
    assert!(read(&wings[0], &oldest, NOW + 2).is_ok(), "reading the oldest cursor makes it most recent");
    let newest = open(&wings[2], NOW + 3);
    let evicted = read(&wings[1], &middle, NOW + 1_000).expect_err("the byte cap evicts the least recently used");
    assert_eq!(evicted.code, "cursor_expired");
    assert!(read(&wings[0], &oldest, NOW + 1_000).is_ok(), "the recently read oldest cursor is retained");
    assert!(read(&wings[2], &newest, NOW + 1_000).is_ok(), "the new cursor is retained");

    let (service, _) = two_row_service();
    let oversized = "x".repeat(CURSOR_MAX_SERIALIZED_BYTES);
    let refused = service.list(request(&oversized, None), NOW).expect_err("a cursor over the byte cap");
    assert_eq!(refused.code, "cursor_limit");
}
