// codechi:test rit
use crate::resident::is_vault_fenced::is_vault_fenced;
use locus_kit::adjectives::AdjectiveExportability;

#[test]
fn private_is_fenced_and_public_is_not() {
    assert!(is_vault_fenced(AdjectiveExportability::Private));
    assert!(!is_vault_fenced(AdjectiveExportability::Public));
}
