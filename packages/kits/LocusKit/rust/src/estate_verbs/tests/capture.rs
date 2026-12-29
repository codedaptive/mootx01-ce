// codechi:test zit
use super::support::*;

// --- capture provenance: confirmation + confidence axes ---

#[test]
fn capture_default_provenance_confirmation_confidence_zero() {
    // A frame that omits confirmation/confidence must produce the SAME
    // provenance bytes as before those slots existed: both default to raw
    // 0 (Unconfirmed / Null), so the confirmation window (bits 18–23) and
    // confidence window (bits 24–29) are both zero. Byte-identical default.
    let estate = make_estate();
    let drawer = basic_capture(&estate, "default provenance", "kitchen");
    assert_eq!(
        Confirmation::from_raw(bit_field::extract_field(drawer.provenance, 18, 6)),
        Confirmation::Unconfirmed
    );
    assert_eq!(
        crate::provenance::Confidence::from_raw(bit_field::extract_field(
            drawer.provenance,
            24,
            6
        )),
        crate::provenance::Confidence::Null
    );
    // Combined confirmation+confidence window (bits 18–29) is zero.
    assert_eq!(drawer.provenance & 0x3FFC_0000, 0);
}

#[test]
fn capture_non_default_provenance_confirmation_confidence_round_trips() {
    // A daemon capturing with a known review status and confidence band
    // records them at birth — no separate confirm/enrichment mutation.
    let estate = make_estate();
    let mut frame = CaptureFrame::new(
        "daemon-confirmed",
        CaptureChannel::Typed,
        "kitchen",
        LatticeAnchor::udc("5"),
        "daemon",
        "test-v1",
    );
    frame.confirmation = Confirmation::AutomatedConfirmed;
    frame.confidence = crate::provenance::Confidence::High;
    let drawer = estate.capture(frame, 1_700_000_001).unwrap();
    assert_eq!(
        Confirmation::from_raw(bit_field::extract_field(drawer.provenance, 18, 6)),
        Confirmation::AutomatedConfirmed
    );
    assert_eq!(
        crate::provenance::Confidence::from_raw(bit_field::extract_field(
            drawer.provenance,
            24,
            6
        )),
        crate::provenance::Confidence::High
    );
    // The confirmation and confidence axes do not disturb source_type (bits 0–5,
    // default User=0) or provenance sensitivity (bits 30–35, default Normal=0).
    assert_eq!(bit_field::extract_field(drawer.provenance, 0, 6), 0);
    assert_eq!(bit_field::extract_field(drawer.provenance, 30, 6), 0);
}

// --- capture validation ---

#[test]
fn capture_empty_content_is_invalid() {
    let estate = make_estate();
    let mut frame = CaptureFrame::new(
        "",
        CaptureChannel::Typed,
        "room",
        LatticeAnchor::udc("5"),
        "alice",
        "test-v1",
    );
    frame.content = String::new();
    let err = estate.capture(frame, 1_700_000_000).unwrap_err();
    assert!(matches!(err, LocusKitError::InvalidContent(_)));
}

#[test]
fn capture_empty_udc_is_invalid() {
    let estate = make_estate();
    let frame = CaptureFrame::new(
        "content",
        CaptureChannel::Typed,
        "room",
        LatticeAnchor::udc(""), // empty UDC code — violates I-5
        "alice",
        "test-v1",
    );
    let err = estate.capture(frame, 1_700_000_000).unwrap_err();
    assert!(matches!(err, LocusKitError::InvalidContent(_)));
}

// --- capture bitmap assembly ---

#[test]
fn capture_sets_active_state_in_adjective_bitmap() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "hello", "kitchen");
    // State Active = 0; bits 0–3 must be zero.
    let state = State::from_raw(drawer.adjective_bitmap & 0x3F);
    assert_eq!(state, State::Active);
}

#[test]
fn capture_stores_content_and_resolves_room() {
    let estate = make_estate();
    let drawer = basic_capture(&estate, "my content", "study");
    assert_eq!(drawer.content, "my content");
    // room is resolved from the node tree via parent_node_id,
    // not stored on the Drawer struct. Verify via resolve_node_names.
    let names = estate.store.resolve_node_names(&[drawer.parent_node_id.clone()]).unwrap();
    let (_, room) = names.get(&drawer.parent_node_id).expect("room node must resolve");
    assert_eq!(room, "study");
}

#[test]
fn capture_uses_default_wing_name() {
    // all captures use the fixed DEFAULT_WING_NAME constant
    // ("Agentic Memory") regardless of the estate's owner identifier.
    // wing resolved from node tree via parent_node_id.
    let estate = make_estate();
    let drawer = basic_capture(&estate, "x", "r");
    let names = estate.store.resolve_node_names(&[drawer.parent_node_id.clone()]).unwrap();
    let (wing, _) = names.get(&drawer.parent_node_id).expect("wing node must resolve");
    assert_eq!(wing, DEFAULT_WING_NAME);
}
