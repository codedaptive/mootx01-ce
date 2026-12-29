// codechi:test rit
use super::*;
use vault_kit::VaultExportScope;

#[test]
fn only_eligible_all_is_resolved() {
    assert!(matches!(resolve_scope("eligible-all"), Some(VaultExportScope::Exportable)));
    for token in ["", "believed", "confirmed", "unconfirmed", "ELIGIBLE-ALL", "unknown"] {
        assert!(resolve_scope(token).is_none(), "{token:?}");
    }
}
