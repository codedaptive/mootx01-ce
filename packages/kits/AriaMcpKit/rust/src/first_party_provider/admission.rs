//! Admission of one provider call. Twin of Swift
//! `FirstPartyProviderAdmission.dispatch`.

use serde_json::Value;

use crate::community_handler::AuthenticatedLane;
use serving_lib::{JSONRPCError, JSONRPCErrorCode};

use super::arguments_not_an_object::arguments_not_an_object;
use super::executor;
use super::{admitted_contract_version, validate_arguments, ProviderHost, CONTRACT_VERSION};

/// Admit one provider call, then execute it. A missing or non-matching
/// compatibility tuple is refused before any session or estate state is
/// touched. An older tuple is held to its own grammar here, so it never
/// reaches an operation or field a newer grammar added; the executor then
/// applies the current grammar to every call. The recall policy is the lane's
/// own: nothing in the request chooses it.
pub(crate) fn dispatch(
    host: &ProviderHost<'_>,
    name: &str,
    arguments: &Value,
    compatibility: Option<&Value>,
    lane: &AuthenticatedLane,
) -> Result<Value, JSONRPCError> {
    let contract_version = compatibility
        .and_then(Value::as_object)
        .and_then(admitted_contract_version)
        .ok_or_else(|| JSONRPCError::new(
            JSONRPCErrorCode::INVALID_PARAMS,
            "stable FirstPartyProvider calls require a matching first_party_provider compatibility record",
        ))?;
    if contract_version != *CONTRACT_VERSION {
        let object = arguments.as_object().ok_or_else(arguments_not_an_object)?;
        validate_arguments(name, object, contract_version)?;
    }
    executor::execute(host, name, arguments, lane.session_id(), lane.recall_policy())
}
