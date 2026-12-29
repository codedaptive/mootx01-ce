//! `transfer_dispatch`: the nine transfer tools' routes for
//! `CommunityDispatch`, their argument parsing (the bookmark and string fields
//! through `bookmark_argument` and `text_argument`) and the answer given
//! without a transfer coordinator (Swift `CommunityContractDispatch`'s transfer
//! routing and parsers).

use serving_lib::{JSONRPCError, JSONRPCErrorCode};
use serde_json::Value;

use super::community_transfer_coordinator::CommunityTransferCoordinator;
use super::transfer_constants::DAEMON_BLOCKED;
use super::transfer_execution_outcome::TransferExecutionOutcome;
use crate::community::contract::validate_empty;
use crate::community::known_fields::known_fields;
use crate::community::{bookmark_argument, text_argument};

/// One parsed tool call, waiting for the coordinator.
type Call = Box<dyn FnOnce(&CommunityTransferCoordinator) -> Value>;

/// Runs one transfer tool. A name outside the nine is `METHOD_NOT_FOUND`;
/// argument errors are `INVALID_PARAMS`, raised before `transfer` is
/// consulted. Without a coordinator every tool, `export_scopes` included,
/// answers `failed{daemon-blocked}` as Swift's `transferUnavailable` does.
pub fn transfer_dispatch(
    transfer: Option<&CommunityTransferCoordinator>,
    name: &str,
    arguments: &Value,
) -> Result<Value, JSONRPCError> {
    let call = route(name, arguments)?;
    Ok(transfer.map_or_else(|| TransferExecutionOutcome::Failed { reason: DAEMON_BLOCKED.into() }.to_json(), call))
}

/// The parsed call of `name`. Each parser checks, in Swift's order, the
/// argument object, then unknown keys, then each field in turn.
fn route(name: &str, arguments: &Value) -> Result<Call, JSONRPCError> {
    let call: Call = match name {
        "moot_community_transfer_import_source" => {
            let fields = known_fields(arguments, name, &["bookmark", "displayName"])?;
            let bookmark = bookmark_argument(fields, name)?;
            let display_name = text_argument(fields, name, "displayName")?;
            Box::new(move |transfer| transfer.import_source(&bookmark, &display_name))
        }
        "moot_community_transfer_import_plan" => {
            let bookmark = bookmark_argument(known_fields(arguments, name, &["bookmark"])?, name)?;
            Box::new(move |transfer| transfer.import_plan(&bookmark))
        }
        "moot_community_transfer_import_execute" => {
            let plan_token = only_text(arguments, name, "planToken")?;
            Box::new(move |transfer| transfer.import_execute(&plan_token))
        }
        "moot_community_transfer_export_destination" => {
            let fields = known_fields(arguments, name, &["bookmark", "fileName"])?;
            let (bookmark, file_name) = (bookmark_argument(fields, name)?, text_argument(fields, name, "fileName")?);
            Box::new(move |transfer| transfer.export_destination(&bookmark, &file_name))
        }
        "moot_community_transfer_export_scopes" => {
            validate_empty(arguments, name)?;
            Box::new(CommunityTransferCoordinator::export_scopes)
        }
        "moot_community_transfer_export_plan" => {
            let fields = known_fields(arguments, name, &["bookmark", "fileName", "scopeToken"])?;
            let bookmark = bookmark_argument(fields, name)?;
            let file_name = text_argument(fields, name, "fileName")?;
            let scope_token = text_argument(fields, name, "scopeToken")?;
            Box::new(move |transfer| transfer.export_plan(&bookmark, &file_name, &scope_token))
        }
        "moot_community_transfer_export_execute" => {
            let plan_token = only_text(arguments, name, "planToken")?;
            Box::new(move |transfer| transfer.export_execute(&plan_token))
        }
        "moot_community_transfer_job_status" => {
            let job_id = only_text(arguments, name, "jobID")?;
            Box::new(move |transfer| transfer.job_status(&job_id))
        }
        "moot_community_transfer_job_cancel" => {
            let job_id = only_text(arguments, name, "jobID")?;
            Box::new(move |transfer| transfer.job_cancel(&job_id))
        }
        _ => return Err(JSONRPCError::new(JSONRPCErrorCode::METHOD_NOT_FOUND, format!("Method not found: {name}"))),
    };
    Ok(call)
}

/// The value of `field` in an argument object that takes only `field`.
fn only_text(arguments: &Value, tool: &str, field: &str) -> Result<String, JSONRPCError> {
    text_argument(known_fields(arguments, tool, &[field])?, tool, field)
}

#[cfg(test)]
#[path = "transfer_dispatch_tests.rs"]
mod tests;
