//! The open lane's read snapshots: the status and body a side-channel GET
//! answers with, built once so the HTTP route and the `Dispatcher` methods
//! return the same bytes. Twin of Swift `AriaReadSnapshot`
//! (Sources/AriaMCP/AriaReadSnapshot.swift).

pub(crate) mod admin_estate_entries;
pub(crate) mod admin_estates_snapshot;
pub(crate) mod lattice_snapshot;

/// One read endpoint's answer: the HTTP status and the JSON body bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadSnapshot {
    /// The HTTP status the route answers with.
    pub status: u16,
    /// The response body, already encoded.
    pub body: Vec<u8>,
}
