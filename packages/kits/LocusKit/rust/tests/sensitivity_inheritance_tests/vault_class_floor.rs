// codechi:test zit
//! Consolidation and fold-in refuse a vague drawer without the inputs' vault-class bit 30.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;

use super::support::*;

/// A vague drawer built from a vault-class constituent must carry bit 30;
/// LocusKit refuses one that does not and files one that does
/// (LOCUSKIT_SPEC § operationalBitmap bit 30).
#[test]
fn consolidate_transactionally_refuses_a_vague_drawer_without_an_inputs_vault_class_bit() {
    let store = new_store();
    let mut vault = constituent_drawer(AdjectiveSensitivity::Normal);
    vault.operational_bitmap |= DrawerFeatureFlags::IS_VAULT_CLASS;
    let c2 = constituent_drawer(AdjectiveSensitivity::Normal);
    let c3 = constituent_drawer(AdjectiveSensitivity::Normal);
    for d in [&vault, &c2, &c3] {
        store.add_drawer(d, NOW).expect("add constituent");
    }
    let ids: Vec<&str> = vec![&vault.id, &c2.id, &c3.id];
    let unmarked = vague_drawer(AdjectiveSensitivity::Normal);
    assert!(store.consolidate_transactionally(&unmarked, &ids, "newton", NOW).is_err());
    let mut marked = vague_drawer(AdjectiveSensitivity::Normal);
    marked.operational_bitmap |= DrawerFeatureFlags::IS_VAULT_CLASS;
    store.consolidate_transactionally(&marked, &ids, "newton", NOW).expect("a marked vague drawer files");
    assert!(store.get_drawer(&marked.id).unwrap().unwrap().is_vault_class());

    // An unmarked constituent that matches the vault-import rule (channel
    // ImportedFile, actor not the JSON or palace importer) is vault-sourced:
    // the floor refuses an unmarked vague drawer too.
    let store = new_store();
    let mut imported = constituent_drawer(AdjectiveSensitivity::Normal);
    imported.operational_bitmap = (imported.operational_bitmap & !0x3F) | CaptureChannel::ImportedFile.raw_value();
    imported.added_by = "vault-author".into();
    let c2 = constituent_drawer(AdjectiveSensitivity::Normal);
    let c3 = constituent_drawer(AdjectiveSensitivity::Normal);
    for d in [&imported, &c2, &c3] {
        store.add_drawer(d, NOW).expect("add constituent");
    }
    assert!(!store.get_drawer(&imported.id).unwrap().unwrap().is_vault_class(), "the constituent is unmarked");
    let ids: Vec<&str> = vec![&imported.id, &c2.id, &c3.id];
    let refused = store.consolidate_transactionally(&vague_drawer(AdjectiveSensitivity::Normal), &ids, "newton", NOW);
    assert!(matches!(refused, Err(locus_kit::error::LocusKitError::InvalidContent(ref m)) if m.contains("bit 30")), "{refused:?}");
    // The same constituents file a marked vague drawer, so the refusal above is
    // the floor and not another precondition.
    let mut marked = vague_drawer(AdjectiveSensitivity::Normal);
    marked.operational_bitmap |= DrawerFeatureFlags::IS_VAULT_CLASS;
    store.consolidate_transactionally(&marked, &ids, "newton", NOW).expect("a marked vague drawer files");
}

/// A fold-in v2 must carry bit 30 when the prior vague item does, even when no
/// constituent does (LOCUSKIT_SPEC § operationalBitmap bit 30).
#[test]
fn fold_in_transactionally_refuses_a_v2_without_the_prior_vague_items_vault_class_bit() {
    let store = new_store();
    let c1 = constituent_drawer(AdjectiveSensitivity::Normal);
    let c2 = constituent_drawer(AdjectiveSensitivity::Normal);
    let c3 = constituent_drawer(AdjectiveSensitivity::Normal);
    for d in [&c1, &c2, &c3] {
        store.add_drawer(d, NOW).expect("add constituent");
    }
    let mut prior = vague_drawer(AdjectiveSensitivity::Normal);
    prior.operational_bitmap |= DrawerFeatureFlags::IS_VAULT_CLASS;
    store.add_drawer(&prior, NOW).expect("add prior vague");
    let ids = vec![c1.id.as_str(), c2.id.as_str(), c3.id.as_str()];
    let mut unmarked = vague_drawer(AdjectiveSensitivity::Normal);
    unmarked.lineage_id = prior.lineage_id;
    assert!(store.fold_in_transactionally(&unmarked, &prior.id, &ids, "newton", NOW).is_err());
    let mut marked = vague_drawer(AdjectiveSensitivity::Normal);
    marked.lineage_id = prior.lineage_id;
    marked.operational_bitmap |= DrawerFeatureFlags::IS_VAULT_CLASS;
    store.fold_in_transactionally(&marked, &prior.id, &ids, "newton", NOW).expect("a marked v2 files");
    assert!(store.get_drawer(&marked.id).unwrap().unwrap().is_vault_class());
}
