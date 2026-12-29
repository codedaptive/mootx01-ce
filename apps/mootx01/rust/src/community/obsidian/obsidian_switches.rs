//! `CommunityObsidianCoordinator::select_vault`, `::enable` and `::disable`:
//! `moot_community_obsidian_select_vault`, `_enable` and `_disable`.

use serde_json::Value;

use super::community_obsidian_coordinator::CommunityObsidianCoordinator;
use super::obsidian_constants::{ACCESS_REVOKED, AUTHORIZATION_MISSING, UNEXPECTED_FAILURE};
use super::obsidian_disable_outcome::ObsidianDisableOutcome;
use super::obsidian_enable_outcome::ObsidianEnableOutcome;
use super::persisted_authorization::PersistedAuthorization;
use super::vault_selection_outcome::VaultSelectionOutcome;
use crate::community::encode_base64::encode_base64;
use crate::community::resolve_bookmark;

impl CommunityObsidianCoordinator {
    /// selected{vaultURL, displayName} when the bookmark names an existing
    /// directory (symlinks followed): the authorization is stored for this
    /// estate with `vaultURL` the bookmark's text unchanged, the bookmark
    /// bytes in base64, and no renewal. The state sidecar is untouched.
    /// denied{vault-authorization-missing} for any other bookmark.
    pub fn select_vault(&self, bookmark: &[u8], display_name: &str) -> Value {
        let _runtime = self.runtime();
        let vault_url = match (std::str::from_utf8(bookmark), resolve_bookmark(bookmark)) {
            (Ok(text), Some(vault)) if vault.is_dir() => text.to_owned(),
            _ => return VaultSelectionOutcome::Denied { reason: AUTHORIZATION_MISSING.into() }.to_json(),
        };
        self.write_authorization(&PersistedAuthorization {
            bookmark_data: encode_base64(bookmark),
            display_name: display_name.to_owned(),
            estate_id: self.estate_id,
            needs_renewal: false,
            renewal_reason: None,
            vault_url: vault_url.clone(),
        });
        VaultSelectionOutcome::Selected { vault_url, display_name: display_name.to_owned() }.to_json()
    }

    /// refused{vault-authorization-missing} when there is no authorization of
    /// this estate's, it needs renewal, or its URL names no folder path; also
    /// when the folder is not a directory, which marks the authorization as
    /// needing renewal{vault-access-revoked}. Otherwise persists enabled with
    /// the interruption cleared and starts the sync: enabled, or, when the
    /// start fails, failed{unexpected-failure} with
    /// interrupted{vault-access-revoked, retryable} persisted.
    pub fn enable(&self) -> Value {
        let mut runtime = self.runtime();
        let refused = || ObsidianEnableOutcome::Refused { reason: AUTHORIZATION_MISSING.into() }.to_json();
        let Some((auth, vault)) = self.startable_vault() else { return refused() };
        if !vault.is_dir() {
            self.mark_needs_renewal(auth, ACCESS_REVOKED);
            return refused();
        }
        let mut state = self.read_state();
        state.enabled = true;
        state.interrupted_reason = None;
        state.interrupted_retryable = None;
        self.write_state(&state);
        if self.start_service(&mut runtime, &vault).is_err() {
            self.mark_interrupted(&mut runtime, ACCESS_REVOKED, true);
            return ObsidianEnableOutcome::Failed { reason: UNEXPECTED_FAILURE.into() }.to_json();
        }
        ObsidianEnableOutcome::Enabled.to_json()
    }

    /// Stops the sync and persists disabled, keeping the checkpoint and any
    /// interruption; the vault's content stays on disk. Always disabledOnly.
    pub fn disable(&self) -> Value {
        let mut runtime = self.runtime();
        self.stop_service(&mut runtime);
        let mut state = self.read_state();
        state.enabled = false;
        self.write_state(&state);
        ObsidianDisableOutcome::DisabledOnly.to_json()
    }
}
