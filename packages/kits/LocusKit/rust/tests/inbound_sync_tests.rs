//! The inbound device-local bit rule at LocusKit's Rust sync seam
//! (`locus_kit::inbound_sync`, LOCUSKIT_SPEC § INBOUND_DEVICE_LOCAL_BITS).
//! Drawer bits 27, 28 and 29
//! describe work done on this device, so a peer's value never sets them here; a
//! value the guard cannot read is refused rather than coerced by storage.
//!
//! The tests live in `inbound_sync_tests/`, one file per behaviour; `support.rs` holds their shared setup.

mod support;
mod bitmap_guard;
mod vault_class_bit;
mod span_encode_debt;
mod ever_accepted_bit;
