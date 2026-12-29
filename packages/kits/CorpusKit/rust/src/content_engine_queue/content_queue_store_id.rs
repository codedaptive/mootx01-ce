// content_queue_store_id.rs: `content_queue_store_id`, the in-memory queue's store UUID.

/// Fixed store UUID for the in-memory queue backend (deterministic).
pub(super) fn content_queue_store_id() -> uuid::Uuid {
    uuid::Uuid::parse_str("3D1FB0A5-52C6-4E7A-9B1B-6E1D5C0A7A42").unwrap()
}
