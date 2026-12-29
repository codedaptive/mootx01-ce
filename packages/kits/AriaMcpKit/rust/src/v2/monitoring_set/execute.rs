//! Runs one monitoring write and confirms it with one read.
use serde_json::{json, Value};

use crate::{
    monitoring_control::MonitoringControl,
};
use serving_lib::JSONRPCError;
use crate::v2::{
    jsonrpc_internal::jsonrpc_internal,
    operation::V2OperationEffect,
    render::{refusal, success, V2OperationalRefusal, V2ResultMeta},
    write_confirmation::V2SettingSetConfirmation,
};

use super::{V2MonitoringSetRequest, MONITORING_SET_TOOL};

/// Execute one monitoring write and reply only once the read confirms it.
///
/// `MonitoringControl::set` is best effort. A missing confirmation therefore
/// does not mean the write failed or that it is safe to retry it: it may have
/// landed after the read became unavailable.
pub fn execute(
    request: V2MonitoringSetRequest,
    control: Option<&dyn MonitoringControl>,
    meta: &V2ResultMeta,
) -> Result<Value, JSONRPCError> {
    let meta = V2ResultMeta {
        build_id: meta.build_id.clone(),
        capability_digest: meta.capability_digest.clone(),
        effect: V2OperationEffect::Write,
        completeness: meta.completeness.clone(),
    };
    let Some(control) = control else {
        return Ok(operational_refusal(
            "monitoring_unavailable",
            "monitoring control is unavailable for this transport",
            &meta,
        ));
    };

    control.set(request.enabled);
    match control.read() {
        Some(enabled) if enabled == request.enabled => {
            // `enabled`, required and the only argument, is the whole argument
            // object.
            let state = if enabled { "enabled" } else { "disabled" };
            let reply = V2SettingSetConfirmation::monitoring(&json!({"enabled": request.enabled}), &json!({"monitoring": state}));
            success(MONITORING_SET_TOOL, &reply.data, &meta, &reply.text).map_err(jsonrpc_internal)
        }
        Some(enabled) => {
            let observed = if enabled { "enabled" } else { "disabled" };
            Ok(operational_refusal(
                "monitoring_unverified",
                &format!(
                    "monitoring write could not be confirmed; the observed state is {observed} and the write may have landed"
                ),
                &meta,
            ))
        }
        None => Ok(operational_refusal(
            "monitoring_unverified",
            "monitoring write could not be confirmed; the write may have landed",
            &meta,
        )),
    }
}

fn operational_refusal(code: &str, message: &str, meta: &V2ResultMeta) -> Value {
    let recovery = (code == "monitoring_unverified").then(|| serde_json::json!({
        "tool": "moot_monitoring_status",
        "arguments": {},
    }));
    refusal(
        MONITORING_SET_TOOL,
        &V2OperationalRefusal {
            code: code.to_owned(),
            message: message.to_owned(),
            retryable: false,
            recovery,
        },
        meta,
    )
}
