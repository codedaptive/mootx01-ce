// codechi:test rit
use super::*;

#[test]
fn default_is_exportable() {
    // The default export scope is the exportable-marked subset, so a
    // default disk export never writes non-exportable/private rows.
    assert_eq!(VaultExportScope::default(), VaultExportScope::Exportable);
}

#[test]
fn from_str_round_trips() {
    for scope in VaultExportScope::all_cases() {
        let s = scope.as_str();
        let parsed = VaultExportScope::from_str(s).expect("must parse back");
        assert_eq!(parsed, *scope);
    }
}

#[test]
fn unknown_scope_returns_none() {
    assert!(VaultExportScope::from_str("bogus").is_none());
}

#[test]
fn believed_chain_has_correct_length() {
    // [CurrentlyBelieve, Any([...3...]), Any([...2...])] = 3 elements.
    assert_eq!(VaultExportScope::Believed.filter_chain().len(), 3);
}

#[test]
fn believed_including_private_chain_matches_believed() {
    // The opt-in scope differs only in the tier partition, not the chain.
    assert_eq!(
        VaultExportScope::BelievedIncludingPrivate.filter_chain(),
        VaultExportScope::Believed.filter_chain()
    );
}

#[test]
fn unconfirmed_chain_has_correct_length() {
    // [Unconfirmed, CurrentlyBelieve] = 2 elements.
    assert_eq!(VaultExportScope::Unconfirmed.filter_chain().len(), 2);
}

#[test]
fn only_the_explicit_scope_includes_private_tier() {
    for scope in VaultExportScope::all_cases() {
        assert_eq!(
            scope.includes_private_tier(),
            *scope == VaultExportScope::BelievedIncludingPrivate
        );
    }
}
