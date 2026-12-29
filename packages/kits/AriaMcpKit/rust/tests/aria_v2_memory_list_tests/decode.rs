// codechi:test rit
//! `MemoryListRequest::decode`: accepted filters, the empty room, and the
//! wire wording of the four refusals it pins (filter, unknown argument, limit, empty wing).

use aria_mcp::v2::memory_list::{MemoryListFilter, MemoryListRequest};
use serde_json::json;

#[test]
fn decoder_allows_absent_or_missing_subject_filter_and_empty_room_is_nil() {
    let decode = |value: serde_json::Value| {
        MemoryListRequest::decode(&serving_lib::JsonValue::try_from(value).expect("arguments convert"))
    };
    let absent = decode(json!({"wing": "Agentic Memory", "room": ""})).unwrap();
    assert_eq!(absent.room, None);
    assert_eq!(absent.filter, None);
    let filtered = decode(json!({"wing": "Agentic Memory", "filter": "missing_subject", "limit": 200})).unwrap();
    assert_eq!(filtered.filter, Some(MemoryListFilter::MissingSubject));
    let exportable = decode(json!({"wing": "Agentic Memory", "filter": "exportable", "limit": 200})).unwrap();
    assert_eq!(exportable.filter, Some(MemoryListFilter::Exportable));
    // The messages are the wire wording; the path is JSONPath.
    let filter = decode(json!({"wing":"Agentic Memory","filter":"all"})).unwrap_err();
    assert_eq!((filter.path.as_str(), filter.message.as_str()),
        ("$.filter", "Argument 'filter' must be 'missing_subject' or 'exportable' when supplied."));
    assert_eq!(filter.allowed, Some(vec!["missing_subject".to_owned(), "exportable".to_owned()]));
    assert_eq!(filter.correction.as_deref(), Some("use 'missing_subject' or 'exportable' as the filter value"));
    let unknown = decode(json!({"wing":"Agentic Memory","extra":true})).unwrap_err();
    assert_eq!((unknown.path.as_str(), unknown.message.as_str()), ("$.extra", "Unknown argument 'extra'."));
    let limit = decode(json!({"wing":"Agentic Memory","limit":201})).unwrap_err();
    assert_eq!(limit.message, "Argument 'limit' must be between 1 and 200.");
    let wing = decode(json!({"wing":""})).unwrap_err();
    assert_eq!(wing.message, "Argument 'wing' must not be empty.");
}
