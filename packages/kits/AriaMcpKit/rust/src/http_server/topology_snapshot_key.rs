//! [`topology_snapshot_key`]: the key a topology snapshot is stored under.

/// The topology snapshot key for an estate: the uppercase hyphenated estate id, as Swift's
/// `uuidString` renders it. `Uuid::to_string` alone is lowercase, so the case is applied here.
pub(super) fn topology_snapshot_key(estate_uuid: [u8; 16]) -> String {
    uuid::Uuid::from_bytes(estate_uuid).to_string().to_uppercase()
}
