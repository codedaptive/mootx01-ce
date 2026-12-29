//! `obsidian_dispatch`: the six Obsidian tools' routes for
//! `CommunityDispatch`, their argument checks and the answers given without an
//! Obsidian coordinator (Swift `CommunityContractDispatch`'s Obsidian routing,
//! `parseVaultSelectionArguments` and the `obsidianUnavailable…` answers).

use serving_lib::{JSONRPCError, JSONRPCErrorCode};
use serde_json::Value;

use super::community_obsidian_coordinator::CommunityObsidianCoordinator;
use super::obsidian_authorization::ObsidianAuthorization;
use super::obsidian_disable_outcome::ObsidianDisableOutcome;
use super::obsidian_enable_outcome::ObsidianEnableOutcome;
use super::obsidian_retry_outcome::ObsidianRetryOutcome;
use super::status_envelope::status_envelope;
use super::vault_selection_outcome::VaultSelectionOutcome;
use crate::community::contract::validate_empty;
use crate::community::known_fields::known_fields;
use crate::community::{bookmark_argument, text_argument};
use crate::obsidian::ObsidianStatus;

/// One checked tool call, waiting for the coordinator.
type Call = Box<dyn FnOnce(&CommunityObsidianCoordinator) -> Value>;

/// The reason every tool answers with when the daemon has no coordinator.
const DAEMON_BLOCKED: &str = "daemon-blocked";

/// Runs one Obsidian tool. A name outside the six is `METHOD_NOT_FOUND`;
/// argument errors are `INVALID_PARAMS`, raised before `obsidian` is
/// consulted. Without a coordinator, status is blocked{daemon-blocked} with no
/// checkpoint, authorization is missing, select_vault is
/// denied{daemon-blocked}, enable and retry are refused{daemon-blocked} and
/// disable is failed{daemon-blocked}, as Swift answers.
pub fn obsidian_dispatch(
    obsidian: Option<&CommunityObsidianCoordinator>,
    name: &str,
    arguments: &Value,
) -> Result<Value, JSONRPCError> {
    let call = route(name, arguments)?;
    Ok(obsidian.map_or_else(|| unavailable(name), call))
}

/// The checked call of `name`. select_vault checks, in Swift's order, the
/// argument object, then unknown keys, then the bookmark, then the display
/// name; the other five take no arguments.
fn route(name: &str, arguments: &Value) -> Result<Call, JSONRPCError> {
    let call: fn(&CommunityObsidianCoordinator) -> Value = match name {
        "moot_community_obsidian_status" => CommunityObsidianCoordinator::status,
        "moot_community_obsidian_authorization" => CommunityObsidianCoordinator::authorization,
        "moot_community_obsidian_enable" => CommunityObsidianCoordinator::enable,
        "moot_community_obsidian_disable" => CommunityObsidianCoordinator::disable,
        "moot_community_obsidian_retry" => CommunityObsidianCoordinator::retry,
        "moot_community_obsidian_select_vault" => {
            let fields = known_fields(arguments, name, &["bookmark", "displayName"])?;
            let bookmark = bookmark_argument(fields, name)?;
            let display_name = text_argument(fields, name, "displayName")?;
            return Ok(Box::new(move |obsidian| obsidian.select_vault(&bookmark, &display_name)));
        }
        _ => return Err(JSONRPCError::new(JSONRPCErrorCode::METHOD_NOT_FOUND, format!("Method not found: {name}"))),
    };
    validate_empty(arguments, name)?;
    Ok(Box::new(call))
}

/// The answer of `name` when the daemon has no Obsidian coordinator.
fn unavailable(name: &str) -> Value {
    let reason = DAEMON_BLOCKED.to_string();
    match name {
        "moot_community_obsidian_status" => {
            status_envelope(&ObsidianStatus::Blocked { reason, checkpoint_at: None, record_count: None })
        }
        "moot_community_obsidian_authorization" => ObsidianAuthorization::Missing.to_json(),
        "moot_community_obsidian_select_vault" => VaultSelectionOutcome::Denied { reason }.to_json(),
        "moot_community_obsidian_enable" => ObsidianEnableOutcome::Refused { reason }.to_json(),
        "moot_community_obsidian_disable" => ObsidianDisableOutcome::Failed { reason }.to_json(),
        _ => ObsidianRetryOutcome::Refused { reason }.to_json(),
    }
}

#[cfg(test)] #[path = "obsidian_dispatch_tests.rs"] mod tests;
