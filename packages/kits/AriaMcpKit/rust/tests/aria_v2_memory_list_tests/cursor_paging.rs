// codechi:test zit
//! Paging over tied event times and the stale, mismatched and expired cursor
//! refusals.

use std::sync::{Arc, Mutex};

use aria_mcp::v2::memory_list::{
    MemoryListAuthorization, MemoryListRequest, MemoryListService, CURSOR_TTL_MILLIS,
};

use super::support::{row, snapshot, uuid, Provider, SharedProvider, ESTATE, NOW};

fn request(cursor: Option<String>) -> MemoryListRequest {
    MemoryListRequest {
        estate_id: None, wing: "Agentic Memory".to_owned(), room: None,
        filter: None, limit: 1, cursor,
    }
}

fn service() -> (MemoryListService<SharedProvider>, Arc<Provider>) {
    let provider = Arc::new(Provider {
        authorization: Mutex::new(MemoryListAuthorization {
            caller_binding: "caller-a".to_owned(), context_id: "context-a".to_owned(), policy_version: "policy-v1".to_owned(),
        }),
        snapshot: Mutex::new(snapshot(vec![
            row("f0000000-0000-4000-8000-000000000000", Some("last")),
            row("10000000-0000-4000-8000-000000000000", Some("first")),
            row("80000000-0000-4000-8000-000000000000", Some("middle")),
        ])),
    });
    (MemoryListService::new(SharedProvider(Arc::clone(&provider)), uuid(ESTATE)), provider)
}

#[test]
fn pages_complete_authorized_state_with_tied_event_times_in_uuid_byte_order() {
    let (service, _) = service();
    let first = service.list(request(None), NOW).unwrap();
    assert_eq!(first.memories[0]["memory_id"], "10000000-0000-4000-8000-000000000000");
    assert!(first.has_more);
    let cursor = first.next_cursor.clone().expect("usable cursor when has_more");

    let second = service.list(request(Some(cursor)), NOW + 1).unwrap();
    assert_eq!(second.memories[0]["memory_id"], "80000000-0000-4000-8000-000000000000");
    assert!(second.has_more);
    assert_eq!(first.revision, second.revision);
}

#[test]
fn stale_expired_and_mismatched_cursors_return_no_page() {
    let (service, provider) = service();
    let first = service.list(request(None), NOW).unwrap();
    let cursor = first.next_cursor.clone().unwrap();

    provider.snapshot.lock().unwrap().rows.push(row("20000000-0000-4000-8000-000000000000", Some("changed")));
    let stale = service.list(request(Some(cursor.clone())), NOW + 1).unwrap_err();
    assert_eq!(stale.code, "cursor_stale");

    let fresh = service.list(request(None), NOW + 2).unwrap();
    let fresh_cursor = fresh.next_cursor.clone().unwrap();
    provider.authorization.lock().unwrap().context_id = "context-b".to_owned();
    let mismatch = service.list(request(Some(fresh_cursor)), NOW + 3).unwrap_err();
    assert_eq!(mismatch.code, "cursor_mismatch");

    provider.authorization.lock().unwrap().context_id = "context-a".to_owned();
    let expiring = service.list(request(None), NOW + 4).unwrap();
    let expired = service.list(request(Some(expiring.next_cursor.unwrap())), NOW + 4 + CURSOR_TTL_MILLIS).unwrap_err();
    assert_eq!(expired.code, "cursor_expired");
}
