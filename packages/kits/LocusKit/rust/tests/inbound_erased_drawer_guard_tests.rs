//! R-7 at LocusKit's Rust inbound sync seam (`locus_kit::inbound_sync`,
//! ruling R-7, severity 1): a sync-tagged write to a drawer this device erased
//! is refused. A drawer is erased here when its id, in either letter case, is
//! in `erasure_ledger` (the local expunge records it), or a local drawers row
//! with that id is tombstoned (state tombstoned, or `tombstonedAt` set). The
//! refusal is `StorageError::ConstraintViolation` carrying
//! `ERASED_DRAWER_WRITE_REFUSAL`; nothing is written, and the scrubbed row and
//! the ledger stay as they were.
//!
//! The three resurrection cases ConvergenceKit traced all arrive here as an
//! ordinary drawer row: the drawers row carries no HLC column, the HLC rides in
//! the engine's envelope, which the seam never reads. So "same or older HLC"
//! is the peer's pre-erase copy as it was stored, and "newer HLC" is a later,
//! edited copy: the refusal reads neither.
//!
//! Every erase in these tests goes through the store's real `expunge_gated`,
//! so the ledger row is the one the product writes.
//!
//! The tests live in `inbound_erased_drawer_guard_tests/`, one file per behaviour; `support.rs` holds their shared setup.

mod support;
mod resurrection;
mod controls;
mod storage_without_ledger;
mod peer_erase_ledgered;
mod peer_erase_markers;
mod peer_erase_refused;
mod peer_delete_of_gone_drawer;
mod peer_delete_refused;
mod already_ledgered;
mod ledger_before_write;
mod ledger_probe_presence;
mod ledger_probe_order;
