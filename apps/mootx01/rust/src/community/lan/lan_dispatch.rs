//! `lan_dispatch`: the five LAN tools' routes for `CommunityDispatch`, their
//! argument check and the answers given without a LAN coordinator (Swift
//! `CommunityContractDispatch`'s LAN routing).

use serving_lib::{JSONRPCError, JSONRPCErrorCode};
use serde_json::Value;

use super::community_lan_coordinator::CommunityLanCoordinator;
use super::lan_constants::LAN_POLICY_DESCRIPTION;
use super::lan_eligibility_outcome::LanEligibilityOutcome;
use super::lan_policy::LanPolicy;
use super::lan_start_outcome::LanStartOutcome;
use super::lan_status::LanStatus;
use super::lan_stop_outcome::LanStopOutcome;
use crate::community::contract::validate_empty;

/// Runs one LAN tool. Every LAN tool takes no arguments, and that check is
/// `INVALID_PARAMS` before `lan` is consulted; a name outside the five is
/// `METHOD_NOT_FOUND`. Without a coordinator, policy is `0/0` with the policy
/// text (no layout to count) and the other four are `failed{daemon-blocked}`.
pub fn lan_dispatch(
    lan: Option<&CommunityLanCoordinator>,
    name: &str,
    arguments: &Value,
) -> Result<Value, JSONRPCError> {
    let call: fn(&CommunityLanCoordinator) -> Value = match name {
        "moot_community_lan_status" => CommunityLanCoordinator::status,
        "moot_community_lan_policy" => CommunityLanCoordinator::policy,
        "moot_community_lan_start" => CommunityLanCoordinator::start,
        "moot_community_lan_stop" => CommunityLanCoordinator::stop,
        "moot_community_lan_refresh_eligibility" => CommunityLanCoordinator::refresh_eligibility,
        _ => return Err(JSONRPCError::new(JSONRPCErrorCode::METHOD_NOT_FOUND, format!("Method not found: {name}"))),
    };
    validate_empty(arguments, name)?;
    Ok(lan.map_or_else(|| unavailable(name), call))
}

/// The answer of `name` when the daemon has no LAN coordinator.
fn unavailable(name: &str) -> Value {
    let reason = "daemon-blocked".to_string();
    match name {
        "moot_community_lan_status" => LanStatus::Failed { reason }.to_json(),
        "moot_community_lan_policy" => LanPolicy {
            eligible_count: 0,
            ineligible_count: 0,
            policy_description: LAN_POLICY_DESCRIPTION.into(),
        }
        .to_json(),
        "moot_community_lan_start" => LanStartOutcome::Failed { reason }.to_json(),
        "moot_community_lan_stop" => LanStopOutcome::Failed { reason }.to_json(),
        _ => LanEligibilityOutcome::Failed { reason }.to_json(),
    }
}

#[cfg(test)]
#[path = "lan_dispatch_tests.rs"]
mod tests;
