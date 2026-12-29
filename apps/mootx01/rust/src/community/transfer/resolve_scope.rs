//! `resolve_scope`: an export scope token as a VaultKit scope.

use vault_kit::VaultExportScope;

use super::transfer_constants::ELIGIBLE_ALL;

/// `eligible-all` is `VaultExportScope::Exportable`; the daemon offers no
/// other scope, so every other token is `None` (Swift `resolveScope`).
pub(super) fn resolve_scope(token: &str) -> Option<VaultExportScope> {
    (token == ELIGIBLE_ALL).then_some(VaultExportScope::Exportable)
}

#[cfg(test)] #[path = "resolve_scope_tests.rs"] mod tests;
