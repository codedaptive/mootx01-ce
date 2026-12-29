// codechi:test zit
use aria_mcp::v2::memory_list::{MemoryListFilter, MemoryListRequest, SNAPSHOT_MAX_ROWS_PER_TABLE};
use serde_json::{json, Value};

use super::support::{request, row, service, snapshot, ESTATE, FIRST, NOW};

/// The request decoder is strict, and a snapshot over the row limit is refused
/// with `inventory_too_large` and no page.
#[test]
fn request_is_strict_and_snapshot_limit_failure_has_no_page() {
    let decode = |value: Value| MemoryListRequest::decode(&value.try_into().unwrap());
    let empty_room = decode(json!({"wing": "Agentic Memory", "room": "", "filter": "missing_subject"}))
        .expect("an empty room decodes");
    assert_eq!(empty_room.room, None);
    assert_eq!(empty_room.filter, Some(MemoryListFilter::MissingSubject));
    assert!(decode(json!({"wing": "Agentic Memory", "unexpected": true})).is_err());
    assert!(decode(json!({"wing": "Agentic Memory", "filter": "all"})).is_err());

    let mut oversized = snapshot(ESTATE, vec![row(FIRST)]);
    oversized.drawer_rows = SNAPSHOT_MAX_ROWS_PER_TABLE + 1;
    let (service, _) = service(oversized);
    let refused = service.list(request("Agentic Memory", None), NOW).expect_err("no page over the row limit");
    assert_eq!(refused.code, "inventory_too_large");
}
