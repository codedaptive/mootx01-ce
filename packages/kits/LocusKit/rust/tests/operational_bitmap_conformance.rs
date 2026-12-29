//! Cookbook §2.4 + §2.8 verification-table conformance gate for the
//! Drawer operational bitmap constants LocusKit owns: CaptureChannel,
//! ContentKind, DrawerFeatureFlags, state-extension flag, and the
//! lineage-clustering flag.
//!
//! Cookbook §2.8: "Implementations MUST surface this table as an
//! automated conformance test that fails when a source constant
//! deviates from spec." When this test fails, the failure message
//! names the specific (constant, expected, actual) triple so the diff
//! against the cookbook is immediate.
//!
//! Note: Tunnel/KGFact/Diary operational bitmaps are LocusKit-internal
//! layouts not specified by cookbook §2.4 v0.6 and are not gated here.
//!
//! The tests live under `operational_bitmap_conformance/`, one file per
//! bitmap region; `support.rs` holds the drawer helper they share.

mod support;
mod channel_and_kind;
mod feature_flags;
mod state_flags;
