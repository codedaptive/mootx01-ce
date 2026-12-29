//! `CommunityTransferCoordinator::export_scopes`:
//! `moot_community_transfer_export_scopes`.
//!
//! No test file of its own: the Swift twin `export_scopes_returns_real_counts`
//! and tests/integration/community_transfer/export_plan.rs
//! (`export_scopes_error_returns_empty_list`) check it.

use serde_json::Value;
use vault_kit::VaultExportScope;

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::export_scope::ExportScope;
use super::export_scopes_result::ExportScopesResult;
use super::transfer_constants::{ELIGIBLE_ALL, ELIGIBLE_ALL_DESCRIPTION};

impl CommunityTransferCoordinator {
    /// The one scope the daemon offers, `eligible-all`, with the number of
    /// drawers `VaultExportScope::Exportable` recalls at every tier (Swift
    /// `exportScopes`; the count is not what export writes, S-526 3b). An
    /// estate read error is no scopes. The recall runs at the clock's one
    /// read for this call.
    pub fn export_scopes(&self) -> Value {
        let scopes = self.estate.scope_sensitivities(VaultExportScope::Exportable, self.now_ms()).map_or_else(
            |_| Vec::new(),
            |drawers| {
                vec![ExportScope {
                    scope_token: ELIGIBLE_ALL.to_owned(),
                    candidate_count: drawers.len(),
                    description: ELIGIBLE_ALL_DESCRIPTION.to_owned(),
                }]
            },
        );
        ExportScopesResult { scopes }.to_json()
    }
}
