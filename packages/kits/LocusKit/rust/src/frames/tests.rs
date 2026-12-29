// codechi:test zit
use super::*;
use crate::drawer_operational::ContentKind;
use crate::adjectives::AdjectiveSensitivity;
use crate::drawer_operational::CaptureChannel;
use crate::estate_types::LatticeAnchor;

#[test]
fn capture_frame_new_defaults() {
    let f = CaptureFrame::new(
        "hello world",
        CaptureChannel::Typed,
        "kitchen",
        LatticeAnchor::udc("5"),
        "alice",
        "test-v1",
    );
    assert_eq!(f.content, "hello world");
    assert_eq!(f.channel, CaptureChannel::Typed);
    assert_eq!(f.sensitivity, AdjectiveSensitivity::Normal);
    assert_eq!(f.kind, ContentKind::Prose);
    assert!(f.lineage_id.is_none());
    assert!(f.prior_id.is_none());
    assert_eq!(f.room, "kitchen");
    assert_eq!(f.lattice_anchor.udc_code, "5");
    assert_eq!(f.added_by, "alice");
    assert_eq!(f.embedding_model_id, "test-v1");
}

#[test]
fn mutation_kind_correct_sensitivity_carries_value() {
    let mk = MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted);
    match mk {
        MutationKind::CorrectSensitivity(s) => {
            assert_eq!(s, AdjectiveSensitivity::Restricted);
        }
        _ => panic!("expected CorrectSensitivity"),
    }
}

#[test]
fn learn_frame_stores_source_and_handle() {
    use crate::estate_types::LatticeAnchor;
    use crate::learned_reference::{LearnMode, RefreshPolicy};
    use crate::source_catalog_entry::{SourceCatalogEntry, SourceKind};
    let source = SourceCatalogEntry::new(
        "src-1",
        SourceKind::User,
        "https://example.com",
        LatticeAnchor::udc("004"),
        1_700_000_000,
        "cataloger",
    );
    let f = LearnFrame::new(source, "https://example.com/page");
    assert_eq!(f.handle, "https://example.com/page");
    assert_eq!(f.source.id, "src-1");
    assert_eq!(f.mode, LearnMode::ByReference);
    assert_eq!(f.refresh_policy, RefreshPolicy::Weekly);
}
