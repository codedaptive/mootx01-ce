//! `CommunityDispatch::dispatch`: runs one community tool, with the argument
//! checks of the identity and estate tools and the identity answer; the review,
//! Obsidian, transfer and LAN tools go to their own routes.

use serving_lib::{JSONRPCError, JSONRPCErrorCode};
use serde_json::{Map, Value};

use super::community_dispatch::CommunityDispatch;
use super::contract_constants::{CONTRACT_ID, CONTRACT_VERSION, FIXTURE_DIGEST, FIXTURE_DIGEST_ALGORITHM};
use super::invalid_params::invalid_params;
use super::mcp_envelope::mcp_envelope;
use super::validate_empty::validate_empty;
use crate::community::estate_lifecycle::{state, EstateLifecycleCoordinator};
use crate::community::known_fields::known_fields;
use crate::community::lan::lan_dispatch;
use crate::community::obsidian::obsidian_dispatch;
use crate::community::review::{review_dispatch, CommunityReviewUnlock};
use crate::community::transfer::{transfer_dispatch, TRANSFER_TOOL_PREFIX};
use crate::community::wire_uuids::wire_uuids;

impl CommunityDispatch {
    /// Runs one tool. Argument errors are `INVALID_PARAMS` and are raised before
    /// the lifecycle, review, Obsidian, transfer or LAN coordinator is
    /// consulted; a name outside this set is `METHOD_NOT_FOUND` (Swift
    /// `CommunityContractDispatch.dispatch`). `unlock` is the caller's
    /// real unlock from the verified dispatcher, never from the arguments: the
    /// review tools read, tombstone and keep their sessions under it, and the
    /// identity, estate, Obsidian, transfer and LAN tools ignore it.
    pub fn dispatch(&self, name: &str, arguments: &Value, unlock: &CommunityReviewUnlock) -> Result<Value, JSONRPCError> {
        match name {
            "moot_community_contract_identity" => {
                // Only a non-empty object is refused: Swift matches `.object`
                // and lets every other argument shape through.
                if arguments.as_object().is_some_and(|fields| !fields.is_empty()) {
                    return Err(invalid_params("moot_community_contract_identity takes no arguments".into()));
                }
                Ok(self.identity_response())
            }
            "moot_community_estate_inspect" => {
                validate_empty(arguments, name)?;
                Ok(self.with_lifecycle(|lc| lc.inspect()))
            }
            "moot_community_estate_create" => {
                let estate_name = non_empty_string(arguments, name, "name")?;
                Ok(self.with_lifecycle(|lc| lc.create(&estate_name)))
            }
            "moot_community_estate_open" => {
                let [estate_id] = wire_uuids(arguments, name, ["estateID"])?;
                Ok(self.with_lifecycle(|lc| lc.open(estate_id)))
            }
            "moot_community_estate_migrate" => {
                let [plan_id] = wire_uuids(arguments, name, ["planID"])?;
                Ok(self.with_lifecycle(|lc| lc.migrate(plan_id)))
            }
            "moot_community_estate_recover" => {
                let choice_id = non_empty_string(arguments, name, "choiceID")?;
                Ok(self.with_lifecycle(|lc| lc.recover(&choice_id)))
            }
            "moot_community_estate_cancel" => {
                let [operation_id] = wire_uuids(arguments, name, ["operationID"])?;
                Ok(self.with_lifecycle(|lc| lc.cancel(operation_id)))
            }
            name if name.starts_with("moot_community_review_") => {
                review_dispatch(self.review.as_deref(), name, arguments, unlock)
            }
            name if name.starts_with("moot_community_obsidian_") => {
                obsidian_dispatch(self.obsidian.as_deref(), name, arguments)
            }
            name if name.starts_with(TRANSFER_TOOL_PREFIX) => {
                transfer_dispatch(self.transfer.as_deref(), name, arguments)
            }
            name if name.starts_with("moot_community_lan_") => lan_dispatch(self.lan.as_deref(), name, arguments),
            _ => Err(JSONRPCError::new(JSONRPCErrorCode::METHOD_NOT_FOUND, format!("Method not found: {name}"))),
        }
    }

    /// Without a lifecycle coordinator every estate tool is `blocked{daemon-blocked}`.
    fn with_lifecycle(&self, call: impl FnOnce(&EstateLifecycleCoordinator) -> Value) -> Value {
        match &self.lifecycle {
            Some(lifecycle) => call(lifecycle),
            None => mcp_envelope(state::blocked("daemon-blocked")),
        }
    }

    fn identity_response(&self) -> Value {
        let mut identity = Map::new();
        for (key, value) in [
            ("contractID", CONTRACT_ID.to_string()),
            ("contractVersion", CONTRACT_VERSION.to_string()),
            ("fixtureDigestAlgorithm", FIXTURE_DIGEST_ALGORITHM.to_string()),
            ("fixtureDigest", FIXTURE_DIGEST.to_string()),
            ("daemonInstanceID", self.state.instance_identifier.to_string()),
            ("estateID", self.state.estate_identifier.to_string()),
        ] {
            identity.insert(key.into(), Value::String(value));
        }
        mcp_envelope(identity)
    }
}

/// The value of `field` in a one-field argument object.
fn single_field<'a>(arguments: &'a Value, tool: &str, field: &str) -> Result<Option<&'a Value>, JSONRPCError> {
    Ok(known_fields(arguments, tool, &[field])?.get(field))
}

fn non_empty_string(arguments: &Value, tool: &str, field: &str) -> Result<String, JSONRPCError> {
    match single_field(arguments, tool, field)? {
        Some(Value::String(text)) if !text.is_empty() => Ok(text.clone()),
        _ => Err(invalid_params(format!("{tool}: '{field}' must be a non-empty string"))),
    }
}

#[cfg(test)] #[path = "dispatch_tests.rs"] mod tests;
