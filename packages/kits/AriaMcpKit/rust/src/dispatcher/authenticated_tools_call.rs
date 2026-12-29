//! `Dispatcher::authenticated_tools_call`: the authenticated lane's `tools/call`.

use std::collections::BTreeMap;

use crate::community_handler::AuthenticatedLane;
use serving_lib::{to_sj, tools_call, JSONRPCError, JSONRPCErrorCode, JsonValue};

use super::authenticated_lane_host::AuthenticatedLaneHost;
use super::schema_version_gate::schema_version_gate;
use super::Dispatcher;

impl Dispatcher {
    /// The authenticated `tools/call`: the `schema_version` gate, the
    /// community branch, the first-party provider branch, then
    /// METHOD_NOT_FOUND. Arguments pass on as sent (`{}` when absent); a
    /// provider call is admitted with its `first_party_provider` tuple.
    pub(super) fn authenticated_tools_call(
        &self, params: Option<&JsonValue>, lane: &AuthenticatedLane,
    ) -> Result<serde_json::Value, JSONRPCError> {
        tools_call(&AuthenticatedLaneHost { dispatcher: self, lane }, params).map(to_sj)
    }

    pub(super) fn authenticated_tool(
        &self, name: &str, arguments: JsonValue, obj: &BTreeMap<String, JsonValue>, lane: &AuthenticatedLane,
    ) -> Result<serde_json::Value, JSONRPCError> {
        schema_version_gate(obj)?;
        let arguments = to_sj(arguments);
        if let Some(handler) = self.community_handler.as_ref().filter(|handler| handler.is_community_tool(name)) {
            return handler.dispatch(name, &arguments, lane.recall_policy());
        }
        if crate::first_party_provider::is_provider_tool(name) {
            let host = crate::first_party_provider::ProviderHost {
                registry: &self.registry,
                posture: self.posture,
                reference_expansion_limits: self.reference_expansion_limits,
                sessions: &self.first_party_sessions,
            };
            let compatibility = obj.get("first_party_provider").cloned().map(to_sj);
            return crate::first_party_provider::dispatch(&host, name, &arguments, compatibility.as_ref(), lane);
        }
        Err(JSONRPCError::new(JSONRPCErrorCode::METHOD_NOT_FOUND, format!("Method not found: {name}")))
    }
}
