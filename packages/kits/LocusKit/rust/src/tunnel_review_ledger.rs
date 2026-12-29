//! Tunnel review-ladder endorsement ledger.
//!
//! The review-ladder record carried in the tunnels table's nullable JSON
//! `ext` column.
//!
//! Ladder: Rejected / Proposed / Endorsed / Accepted. A model (AI)
//! reviewer may reject and endorse; ONLY the user accepts — edge
//! activation stays human-authoritative. "Endorsed" is NOT a lifecycle
//! case: it is bit 14 of `operational_bitmap` on a still-Proposed
//! tunnel, and this ledger is the record behind that bit.
//!
//! ## Wire shape (identical in both ports, canonical serialization)
//!
//! ```json
//! {
//!   "endorsements": [{"at": "2026-08-07T12:00:00Z", "by": "claude", "tier": 2}],
//!   "objections":   [{"at": "2026-08-07T12:05:00Z", "by": "apple-onboard", "tier": 2}],
//!   "reviewedBy":   "owner"
//! }
//! ```
//!
//! ## Determinism contract (golden-fixture tested against Swift)
//!
//! - object keys sorted byte-lexicographically at EVERY level,
//! - entry arrays sorted by `by` ascending (byte order), one entry per
//!   distinct reviewer (idempotent re-record updates at/tier only),
//! - compact output (no whitespace),
//! - string escaping: `\"`, `\\`, `\b`, `\f`, `\n`, `\r`, `\t`, and
//!   `\u00xx` (lowercase hex) for other control characters,
//! - empty arrays and absent `reviewedBy` are OMITTED,
//! - timestamps are whole-second UTC ISO-8601 (`yyyy-MM-ddTHH:mm:ssZ`),
//!   written by callers through the public PersistenceKit codec
//!   (`persistence_kit::timestamp::format_iso8601_whole_seconds`).
//!
//! Serialization does not go through `serde_json::to_string`: GLK's dependency
//! graph enables serde_json's `preserve_order` feature, and cargo feature
//! unification would silently flip map ordering under this crate too. The
//! hand-rolled canonical writer is immune to that.
//!
//! ## Tolerance contract
//!
//! - `None` / empty `ext` parses to the empty ledger.
//! - Unknown top-level keys are preserved verbatim on rewrite (the
//!   `ext` column is the shared forward-compat slot).
//! - Malformed JSON, or a KNOWN key with the wrong shape, throws
//!   `LocusKitError::InvalidContent` (fail-loud — never overwritten).

mod tunnel_review_entry;
mod tunnel_review_ledger_parse;
mod tunnel_review_ledger_partial_eq;
mod tunnel_review_ledger_record;
mod tunnel_review_ledger_serialize;
mod tunnel_review_ledger_struct;
#[cfg(test)]
mod tests;

pub use self::tunnel_review_entry::TunnelReviewEntry;
pub use self::tunnel_review_ledger_struct::TunnelReviewLedger;
