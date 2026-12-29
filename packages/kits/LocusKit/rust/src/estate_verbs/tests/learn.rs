// codechi:test zit
use super::support::*;

fn sample_source() -> crate::source_catalog_entry::SourceCatalogEntry {
    crate::source_catalog_entry::SourceCatalogEntry::new(
        "src-1",
        crate::source_catalog_entry::SourceKind::User,
        "https://example.com",
        // A genuine, non-empty anchor — what the learned reference inherits.
        LatticeAnchor::udc("004"),
        1_700_000_000,
        "cataloger",
    )
}

#[test]
fn learn_writes_genuine_anchor_from_source() {
    // learn succeeds on a normal path: it derives the reference's
    // genuine anchor from the source catalog entry and persists it. No
    // sentinel identity is written.
    let estate = make_estate();
    let frame = LearnFrame::new(sample_source(), "https://example.com/page");
    let reference = estate.learn(frame, 1_700_000_100).expect("learn should succeed");

    // Anchor is the source's genuine anchor, never a sentinel.
    assert_eq!(reference.lattice_anchor.udc_code, "004");
    assert!(!reference.lattice_anchor.udc_code.is_empty());
    assert_eq!(reference.source_catalog_id, "src-1");
    assert_eq!(reference.handle, "https://example.com/page");
    assert_eq!(reference.added_by, "learn");

    // Operational axes decode back: mode=byReference (default),
    // refresh=weekly (default), source=user (from catalog kind).
    assert_eq!(reference.mode(), crate::learned_reference::LearnMode::ByReference);
    assert_eq!(
        reference.refresh_policy(),
        crate::learned_reference::RefreshPolicy::Weekly
    );
    assert_eq!(
        reference.acquisition_source(),
        crate::learned_reference::LearnedReferenceSource::User
    );

    // The reference is durable and queryable.
    let fetched = estate
        .store
        .get_learned_reference(&reference.id)
        .unwrap()
        .expect("learned reference must be persisted");
    assert_eq!(fetched.lattice_anchor.udc_code, "004");

    // The source was cataloged durably and is queryable by handle.
    let cataloged = estate
        .store
        .source_catalog_entry_for_handle("https://example.com")
        .unwrap()
        .expect("source must be cataloged");
    assert_eq!(cataloged.id, "src-1");
}

#[test]
fn learn_encodes_mode_and_refresh_policy() {
    let estate = make_estate();
    let mut frame = LearnFrame::new(sample_source(), "https://example.com/doc");
    frame.mode = crate::learned_reference::LearnMode::ByIngestion;
    frame.refresh_policy = crate::learned_reference::RefreshPolicy::Daily;
    let reference = estate.learn(frame, 1_700_000_200).expect("learn should succeed");
    assert_eq!(reference.mode(), crate::learned_reference::LearnMode::ByIngestion);
    assert_eq!(
        reference.refresh_policy(),
        crate::learned_reference::RefreshPolicy::Daily
    );
}

#[test]
fn learn_reuses_existing_catalog_entry() {
    // Two learns from the same source handle share one catalog entry.
    let estate = make_estate();
    let r1 = estate
        .learn(LearnFrame::new(sample_source(), "https://example.com/a"), 1_700_000_300)
        .expect("first learn");
    // A second source value with the same handle but a different id must
    // NOT create a second catalog entry; the existing one is reused.
    let mut other = sample_source();
    other.id = "src-2".to_string();
    let r2 = estate
        .learn(LearnFrame::new(other, "https://example.com/b"), 1_700_000_400)
        .expect("second learn");
    assert_eq!(r1.source_catalog_id, "src-1");
    assert_eq!(r2.source_catalog_id, "src-1", "existing catalog entry must be reused");
}

#[test]
fn learn_fails_loud_only_on_empty_handle() {
    // Fail loud ONLY on genuinely invalid input — an empty reference
    // handle. A valid handle succeeds (see learn_writes_genuine_anchor).
    let estate = make_estate();
    let err = estate
        .learn(LearnFrame::new(sample_source(), ""), 1_700_000_500)
        .unwrap_err();
    assert!(
        matches!(err, LocusKitError::InvalidContent(_)),
        "empty handle must return InvalidContent, got: {:?}",
        err
    );
}
