// codechi:test rit
//! A grant signed before the hop verifies after it, in each pre-1.17 port's form.
use std::sync::Arc;
use convergence_kit::{verify_signature, LocalIdentity};
use genius_locus_kit::{estate_format::EstateFormatVersion, Grant, GrantLifetime, GrantScope, GrantStore, GrantStoreError};
use genius_locus_kit_migrations::migrate_grant_wire_form;
use uuid::Uuid;

use super::support::{estate, grant, set_columns, NOW};

/// Seconds since 2001-01-01 for `unix` seconds on the millisecond grid, built
/// as Swift's codec builds the `Date` it reads (whole seconds plus `ms / 1000`),
/// which is the `Date` the pre-1.17 Swift writer encoded.
fn swift_reference_seconds(unix: f64) -> f64 {
    let ms = (unix * 1000.0).round() as i64;
    (ms.div_euclid(1000) - 978_307_200) as f64 + ms.rem_euclid(1000) as f64 / 1000.0
}

/// Sign `g` as `issue_grant` does, store it, rewrite its JSON columns to the
/// given pre-1.17 texts on a 1.16 estate, run the hop, and return whether the
/// grant read back from a fresh storage verifies, plus the grant read back.
fn verifies_after_hop(mut g: Grant, legacy_scope: &str, legacy_lifetime: &str) -> (bool, Grant) {
    let identity = LocalIdentity::from_secret([9u8; 32]);
    g.signature = identity.sign(&g.signing_payload()).to_vec();
    let (db, storage) = estate(EstateFormatVersion::V1_16);
    let store = GrantStore::new(Arc::clone(&storage)).unwrap();
    store.insert(&g).unwrap();
    set_columns(storage.as_ref(), g.id, legacy_scope, legacy_lifetime);
    assert!(matches!(store.get(g.id), Err(GrantStoreError::LegacyWireForm { .. })), "refused before the hop");
    let report = migrate_grant_wire_form(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    assert_eq!((report.converted, report.unreadable_ids.len()), (1, 0));
    let read = GrantStore::new(db.storage()).unwrap().get(g.id).unwrap().expect("stored").grant;
    assert_eq!(read.signature, g.signature, "the hop does not re-sign");
    // Federation rebuilds the payload with the initial budget; a fresh grant
    // carries it, so `signing_payload` is the same bytes.
    (verify_signature(&read.signature, &read.signing_payload(), &identity.public_key_bytes()), read)
}

#[test]
fn a_grant_signed_in_the_pre_1_17_rust_form_verifies_after_the_hop_without_re_signing() {
    // Issued between milliseconds; `issue_grant` signs the stored millisecond.
    let issued_at = Grant::stored_instant(1_780_272_000.123_456_7);
    let deadline = Grant::stored_instant(1_780_358_400.987_654_3);
    let g = grant(GrantScope::Room("study/notes".into()), GrantLifetime::Until(deadline), issued_at);
    // The pre-1.17 Rust writer: the same tagged scope, the deadline as a serde number.
    let scope = serde_json::to_string(&g.scope).unwrap();
    let lifetime = format!(r#"{{"type":"until","deadline":{}}}"#, serde_json::to_string(&deadline).unwrap());
    let (verifies, read) = verifies_after_hop(g.clone(), &scope, &lifetime);
    assert!(verifies, "a grant signed before the hop verifies after it");
    assert_eq!(read.lifetime, g.lifetime);
}

#[test]
fn a_grant_signed_in_the_pre_1_17_swift_form_verifies_after_the_hop_without_re_signing() {
    let issued_at = Grant::stored_instant(1_780_272_000.123_456_7);
    let deadline = Grant::stored_instant(1_780_358_400.987_654_3);
    let id = Uuid::parse_str("6f1c0f4e-5a3b-4c2d-9e8f-0a1b2c3d4e5f").unwrap();
    let g = grant(GrantScope::SingleRow(id), GrantLifetime::Until(deadline), issued_at);
    // The pre-1.17 Swift writer: synthesized Codable, uppercase `uuidString`,
    // the deadline as reference-date seconds.
    let scope = r#"{"singleRow":{"_0":"6F1C0F4E-5A3B-4C2D-9E8F-0A1B2C3D4E5F"}}"#;
    let lifetime = format!(r#"{{"until":{{"_0":{}}}}}"#, serde_json::to_string(&swift_reference_seconds(deadline)).unwrap());
    let (verifies, read) = verifies_after_hop(g.clone(), scope, &lifetime);
    assert!(verifies, "a grant signed before the hop verifies after it");
    assert_eq!(read.scope, g.scope);
    assert_eq!(read.lifetime, g.lifetime);
}

#[test]
fn a_deadline_off_the_millisecond_grid_moves_to_its_millisecond_and_fails_verification() {
    // Only a grant written by hand carries such a deadline; the hop never
    // widens access, so federation refuses it rather than trusting it.
    let deadline = 1_780_358_400.987_654_3;
    let g = grant(GrantScope::WholeEstate, GrantLifetime::Until(deadline), Grant::stored_instant(1_780_272_000.0));
    let lifetime = format!(r#"{{"type":"until","deadline":{}}}"#, serde_json::to_string(&deadline).unwrap());
    let (verifies, read) = verifies_after_hop(g, r#"{"type":"wholeEstate"}"#, &lifetime);
    assert!(!verifies, "a signature over an instant the store cannot keep must not verify");
    assert_eq!(read.lifetime, GrantLifetime::Until(Grant::stored_instant(deadline)));
}
