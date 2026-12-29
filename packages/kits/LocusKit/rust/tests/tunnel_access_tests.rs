//! Tunnels follow the access rules, and an unset lineage decodes the same way
//! on every read:
//! - `add_tunnel` and `stamp_tunnel_adjective_bitmap` refuse a sensitivity
//!   off the four tiers, a trust raw above 6 and secret with public, naming
//!   the field and never the value, and write nothing (LOCUSKIT_SPEC
//!   § FACT_SOURCE_REGRADE, Receiver, The local tunnel writers);
//! - `add_tunnel` stores the highest of the caller's tier and its endpoint
//!   drawers' tiers in bits 6-11, an off-tier endpoint read up, as Swift
//!   `DrawerStore.addTunnel` does, and refuses a public tunnel to a secret
//!   drawer (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, The local tunnel
//!   writers);
//! - every other tunnel writer (the supersession cascade, the capture batch,
//!   consolidation, the fold-in, the restamp) stamps through the same helper
//!   (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, The local tunnel writers);
//! - a drawer whose stored lineage is empty decodes to its own row key, so its
//!   fingerprint is the same on every read.
//!
//! The tests live under `tunnel_access_tests/`, one file per behaviour; the shared helpers are in `support.rs`.

mod support;
mod writer_refusals;
mod endpoint_tier;
mod empty_lineage;
mod writer_stamping;
