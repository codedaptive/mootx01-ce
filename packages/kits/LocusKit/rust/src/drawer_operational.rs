//! Operational bitmap value types and adjective bitmap accessors for the
//! `Drawer` entity: the operational axis (capture channel, content kind,
//! feature flags and derived-signal bits) and the adjective axis.
//!
//! Layout per cookbook §2.4 (Drawer operational layout, v0.6 6-bit floor) and
//! the verification table in §2.8.
//!
//! ## Drawer operational layout (cookbook §2.4 v0.6)
//!
//! ```text
//! bits 0–5    capture_channel        (contiguous, 6 cases at raw 0..5)
//! bits 6–11   content_kind           (contiguous, 8 cases at raw 0..7)
//! bits 12–23  feature_flags          (bitset: 10 named bits 12..21, vague_level 22..23)
//! bit  24     state_extension flag
//! bit  25     lineage_clustering flag
//! bit  26     is_anomalous — low-cohesion outlier flag (LOCUSKIT_INTERFACE, Anomalous-flag write primitive)
//! bit  27     span_indexed — encoder span rows exist for the current content
//!             (Encoder Rerank Program)
//! bit  28     facts_extracted — fact extraction settled for the current content
//! bit  29     facts_rejected — the active recipe rejected the current content
//! bit  30     is_vault_class — captured by vault import; the Jev judge's gate
//!             keeps the text on the device (LOCUSKIT_SPEC §
//!             operationalBitmap bit 30). Outside
//!             the 12–23 region: the capture seam keeps it through `CAPTURE_MASK`
//! bit  31     ever_accepted — the drawer was accepted at some point; sticky, so
//!             erase stays refused after it leaves accepted (S-3)
//! bit  32     subject_not_subject — the subject batch could not decode the row;
//!             subject debt for no producer until a content write clears it (B-21a)
//! bits 33–63  FREE (bit 63 never)
//! ```
//!
//! Flags are `pub const` i64 values in the `DrawerFeatureFlags` namespace,
//! tested with `Drawer::has_feature_flag`.

// Substrate primitives (SimHash, OR-reduce, Fingerprint256, HLC) live in substrate-types,
// substrate-kernel and substrate-ml. Do not reimplement them in this module.

mod capture_channel;
mod capture_channel_raw;
mod content_kind;
mod content_kind_raw;
mod drawer_feature_flags;
mod drawer_feature_flags_field_bits;
mod drawer_feature_flags_operational_bits;
mod drawer_operational_accessors;
mod drawer_state_accessors;
#[cfg(test)]
mod tests;

pub use self::capture_channel::CaptureChannel;
pub use self::content_kind::ContentKind;
pub use self::drawer_feature_flags::DrawerFeatureFlags;
