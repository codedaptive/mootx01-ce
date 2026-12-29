//! KG facts anchored to a secret-tier drawer stay out of a default-scope export.

use std::sync::{Arc, Mutex};

use locus_kit::{
    adjectives::AdjectiveSensitivity, drawer_operational::CaptureChannel, estate_types::LatticeAnchor,
    frames::CaptureFrame,
};
use vault_kit::VaultExportScope;

use super::support::{all_markdown, bridge, open_one, temp_vault, NOW};

#[test]
fn cand050_kg_facts_excluded_for_secret_anchored_drawers() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));

    let mut normal_frame = CaptureFrame::new(
        "normal drawer content",
        CaptureChannel::Typed,
        "tiers",
        LatticeAnchor::udc("000"),
        "cand050-test",
        "test-v1",
    );
    normal_frame.sensitivity = AdjectiveSensitivity::Normal;
    let normal_drawer = coord.lock().unwrap().capture(&handle, normal_frame, NOW).expect("capture normal");

    let mut secret_frame = CaptureFrame::new(
        "secret drawer content",
        CaptureChannel::Typed,
        "tiers",
        LatticeAnchor::udc("000"),
        "cand050-test",
        "test-v1",
    );
    secret_frame.sensitivity = AdjectiveSensitivity::Secret;
    let secret_drawer = coord.lock().unwrap().capture(&handle, secret_frame, NOW).expect("capture secret");

    coord
        .lock()
        .unwrap()
        .add_kg_fact(
            &handle,
            "tag:normal-tag",
            "tagged",
            &normal_drawer.id,
            &normal_drawer.id,
            NOW / 1000,
        )
        .expect("add normal KG fact");
    coord
        .lock()
        .unwrap()
        .add_kg_fact(
            &handle,
            "tag:secret-tag",
            "tagged",
            &secret_drawer.id,
            &secret_drawer.id,
            NOW / 1000,
        )
        .expect("add secret KG fact");

    let vault = temp_vault("cand050");
    bridge(&coord)
        .export(&handle, vault.path(), NOW, VaultExportScope::Believed, None)
        .expect("export");

    let exported_md = all_markdown(vault.path());

    // The normal drawer and its KG-backed tag must appear in the export.
    assert!(
        exported_md.contains("normal drawer content"),
        "CAND-050: normal drawer content must appear in export"
    );
    assert!(
        exported_md.contains("normal-tag"),
        "CAND-050: normal-tier KG tag must appear in export"
    );
    // Secret-anchored KG fact (tag) must NOT appear — the tag value
    // is derived from the KG fact's subject field ("tag:secret-tag").
    assert!(
        !exported_md.contains("secret-tag"),
        "CAND-050: secret-anchored KG tag must not appear in default-scope export"
    );
}
