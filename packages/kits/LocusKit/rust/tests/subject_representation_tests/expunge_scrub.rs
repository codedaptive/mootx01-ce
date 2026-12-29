// codechi:test zut
//! Expunge clears the subject trio with the content.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_store::DrawerStore;

use super::support::*;

// ---------------------------------------------------------------------------
// NULL-on-content-write (regeneration trigger + erasure scrub)
// ---------------------------------------------------------------------------

#[test]
fn expunge_clears_subject_with_content() {
    let store = new_store();
    let id = make_id();
    store.add_drawer(&sample_drawer(&id), NOW).expect("add");
    store
        .set_subject_representation(&id, "Derived subject line.", AI_V1, NOW + 100, TEST_ACTOR, None)
        .expect("set subject");

    store
        .expunge_gated(&id, "test", None, NOW + 200, false, AdjectiveSensitivity::Secret, false)
        .expect("expunge_gated");

    let d = get(&store, &id);
    assert_eq!(d.content, "");
    // The subject is content-derived text: it must not outlive the
    // erased content.
    assert!(d.subject.is_none());
    assert!(d.subject_pipeline_version.is_none());
    assert!(d.subject_at.is_none());
}
