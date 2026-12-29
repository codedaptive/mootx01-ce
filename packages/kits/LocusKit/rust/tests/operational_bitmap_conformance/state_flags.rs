// codechi:test zit
//! State-extension (24), lineage-clustering (25) and anomalous (26) flags,
//! and the all-axes composite.

use locus_kit::drawer_operational::{CaptureChannel, ContentKind, DrawerFeatureFlags};
use super::support::conformance_drawer;

// ============================================================
// State-extension + lineage-clustering flags (cookbook §2.4 bits 24, 25)
// ============================================================

/// Bit 24 sets `state_extension_active` and does not fire
/// `lineage_clustering_active`. Cookbook §2.4 bit 24.
#[test]
fn state_extension_active_at_bit_24() {
    let d = conformance_drawer(1 << 24);
    assert!(
        d.state_extension_active(),
        "bit 24 must set state_extension_active"
    );
    assert!(
        !d.lineage_clustering_active(),
        "bit 24 must not trigger lineage_clustering_active"
    );
}

/// Bit 25 sets `lineage_clustering_active` and does not fire
/// `state_extension_active`. Cookbook §2.4 bit 25.
#[test]
fn lineage_clustering_active_at_bit_25() {
    let d = conformance_drawer(1 << 25);
    assert!(
        d.lineage_clustering_active(),
        "bit 25 must set lineage_clustering_active"
    );
    assert!(
        !d.state_extension_active(),
        "bit 25 must not trigger state_extension_active"
    );
}

// ============================================================
// Anomalous flag (cookbook §2.4 bit 26)
// ============================================================

/// Bit 26 sets `is_anomalous` and does not fire `state_extension_active` or
/// `lineage_clustering_active`. Cookbook §2.4 bit 26.
#[test]
fn is_anomalous_at_bit_26() {
    let d = conformance_drawer(1 << 26);
    assert!(
        d.is_anomalous(),
        "bit 26 must set is_anomalous"
    );
    assert!(
        !d.state_extension_active(),
        "bit 26 must not trigger state_extension_active"
    );
    assert!(
        !d.lineage_clustering_active(),
        "bit 26 must not trigger lineage_clustering_active"
    );
}

/// Wire-value conformance gate: `IS_ANOMALOUS` must be exactly `1 << 26`.
/// Fails immediately if the constant drifts from the cookbook spec.
#[test]
fn is_anomalous_wire_value_matches_cookbook() {
    assert_eq!(
        locus_kit::drawer_operational::DrawerFeatureFlags::IS_ANOMALOUS,
        1_i64 << 26,
        "IS_ANOMALOUS expected bit 26 (={}), got {}",
        1_i64 << 26,
        locus_kit::drawer_operational::DrawerFeatureFlags::IS_ANOMALOUS
    );
}

/// Isolation: bit 26 must NOT alias bits 24 or 25.
#[test]
fn is_anomalous_does_not_alias_bits_24_or_25() {
    let d24 = conformance_drawer(1 << 24);
    let d25 = conformance_drawer(1 << 25);
    assert!(!d24.is_anomalous(), "bit 24 must not set is_anomalous");
    assert!(!d25.is_anomalous(), "bit 25 must not set is_anomalous");
    // Bit 26 must not alias the neighbouring state flags.
    let d26 = conformance_drawer(1 << 26);
    assert!(!d26.state_extension_active(), "bit 26 must not trigger state_extension_active");
    assert!(!d26.lineage_clustering_active(), "bit 26 must not trigger lineage_clustering_active");
}

// ============================================================
// Full composite — all axes simultaneously
// ============================================================

/// captureChannel=Ocr(2) | contentKind=Code(1)<<6 | hasImage(1<<14) | isPinned(1<<16)
/// = 2 | 0x40 | 0x4000 | 0x10000 = 0x14042.
/// A composite that sets neither bit 24 nor bit 25 returns false for both flags.
#[test]
fn composite_operational_roundtrip() {
    let raw: i64 = CaptureChannel::Ocr.raw_value()
        | (ContentKind::Code.raw_value() << 6)
        | DrawerFeatureFlags::HAS_IMAGE
        | DrawerFeatureFlags::IS_PINNED;
    assert_eq!(
        raw, 0x14042,
        "composite encoding mismatch: {} != 0x14042",
        raw
    );

    // Round-trip every axis.
    assert_eq!(CaptureChannel::from_raw(raw & 0x3F), CaptureChannel::Ocr);
    assert_eq!(ContentKind::from_raw((raw >> 6) & 0x3F), ContentKind::Code);
    assert_eq!(
        raw & DrawerFeatureFlags::HAS_IMAGE,
        DrawerFeatureFlags::HAS_IMAGE
    );
    assert_eq!(
        raw & DrawerFeatureFlags::IS_PINNED,
        DrawerFeatureFlags::IS_PINNED
    );

    // Bits 24 and 25 are not set in this composite — both flags must be false.
    let d = conformance_drawer(raw);
    assert!(
        !d.state_extension_active(),
        "composite without bit 24 must not report state_extension_active"
    );
    assert!(
        !d.lineage_clustering_active(),
        "composite without bit 25 must not report lineage_clustering_active"
    );
}
