// codechi:test zit
use super::support::{drawer_frame_with_flags, make_estate_with_store, NOW};
use crate::drawer_operational::{CaptureChannel, DrawerFeatureFlags};
use crate::drawer_store::DrawerStore;
use crate::estate_types::LatticeAnchor;
use crate::frames::CaptureFrame;

/// Default frame produces no feature flags; bits 12–23 of the operational
/// bitmap are all zero.
#[test]
fn feature_flags_default_produces_zero_feature_bits() {
    let (estate, store) = make_estate_with_store();
    let frame = drawer_frame_with_flags("plain drawer", 0);
    let drawer = estate.capture(frame, NOW).unwrap();
    let loaded = store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(
        loaded.operational_bitmap & DrawerFeatureFlags::FIELD_MASK,
        0
    );
    assert_eq!(loaded.feature_flags(), 0);
}

/// `HAS_LINKS | HAS_ATTACHMENTS` round-trips and sets the exact bits 12–23;
/// the encoded value is `0x9000`.
#[test]
fn has_links_has_attachments_encodes_to_0x9000() {
    let (estate, store) = make_estate_with_store();
    let flags = DrawerFeatureFlags::HAS_LINKS | DrawerFeatureFlags::HAS_ATTACHMENTS;
    let frame = drawer_frame_with_flags("linked drawer", flags);
    let drawer = estate.capture(frame, NOW).unwrap();
    let loaded = store.get_drawer(&drawer.id).unwrap().unwrap();
    // hasLinks = 1<<15 = 0x8000, hasAttachments = 1<<12 = 0x1000 → 0x9000
    assert_eq!(
        loaded.operational_bitmap & DrawerFeatureFlags::FIELD_MASK,
        0x9000
    );
    assert!(loaded.has_feature_flag(DrawerFeatureFlags::HAS_LINKS));
    assert!(loaded.has_feature_flag(DrawerFeatureFlags::HAS_ATTACHMENTS));
    // No other feature flags set.
    assert!(!loaded.has_feature_flag(DrawerFeatureFlags::HAS_VOICE));
    assert!(!loaded.has_feature_flag(DrawerFeatureFlags::HAS_IMAGE));
    assert!(!loaded.has_feature_flag(DrawerFeatureFlags::IS_PINNED));
}

/// The channel/kind bits (0–11) are not disturbed by feature flags.
#[test]
fn feature_flags_do_not_disturb_channel_or_kind_bits() {
    let (estate, store) = make_estate_with_store();
    let mut frame = CaptureFrame::new(
        "test",
        CaptureChannel::Ocr, // raw 2 → bits 0–5
        "test-room",
        LatticeAnchor::udc("4"),
        "test-agent",
        "minilm-v6",
    );
    frame.kind = crate::drawer_operational::ContentKind::Code; // raw 1 → bits 6–11
    frame.feature_flags = DrawerFeatureFlags::HAS_LINKS;
    let drawer = estate.capture(frame, NOW).unwrap();
    let loaded = store.get_drawer(&drawer.id).unwrap().unwrap();
    assert_eq!(loaded.capture_channel(), CaptureChannel::Ocr);
    assert_eq!(
        loaded.content_kind(),
        crate::drawer_operational::ContentKind::Code
    );
    assert!(loaded.has_feature_flag(DrawerFeatureFlags::HAS_LINKS));
}

/// `HAS_LINKS | HAS_ATTACHMENTS` gives feature-flag bits `0x9000`.
#[test]
fn feature_flags_swift_rust_parity() {
    let (estate, _store) = make_estate_with_store();
    let flags = DrawerFeatureFlags::HAS_LINKS | DrawerFeatureFlags::HAS_ATTACHMENTS;
    let drawer = estate
        .capture(drawer_frame_with_flags("parity", flags), NOW)
        .unwrap();
    assert_eq!(
        drawer.operational_bitmap & DrawerFeatureFlags::FIELD_MASK,
        0x9000
    );
}
