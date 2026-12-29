//! `Dispatcher::tools_call`: the open lane's `tools/call`.
//!
//! Over 150 lines: `tools_call` is one method whose guards run in a fixed
//! order (the `memory` intercept, transform, decode, frozen refusal, record,
//! execute, egress), and it cannot be split without a logic edit.

use std::sync::Arc;
use crate::estate_posture::EstatePosture;
use serving_lib::{JSONRPCError, JSONRPCErrorCode, JsonValue};

use super::Dispatcher;

impl Dispatcher {
    pub(super) fn tools_call(&self, name: &str, arguments: JsonValue) -> Result<serde_json::Value, JSONRPCError> {
        let _withheld_call = crate::v2::report_withheld::CallGuard::new();
        let _chest_diversity_call = crate::v2::chest_diversity::CallGuard::new();
        let _event_window_call = crate::v2::event_window::CallGuard::new();
        let args_map = match arguments.as_object() {
            Some(args) => args.clone(),
            None => {
                let message =
                    "tools/call arguments must be an object for the active ARIA v2 surface";
                return Err(JSONRPCError {
                    code: JSONRPCErrorCode::INVALID_PARAMS,
                    message: message.to_owned(),
                    data: Some(serde_json::json!({
                        "code": "invalid_argument",
                        "path": crate::v2::codec::json_path("arguments"),
                        "message": message,
                        "correction": "Call moot_monitoring_status with an empty arguments object."
                    })),
                });
            }
        };

        if name == "memory" {
            let now_ms = crate::dispatch::bench_clock_now();
            if !self.memory_tool_enabled {
                return crate::memory_adapter::dispatch_memory(
                    &args_map,
                    &self.registry,
                    self.memory_tool_enabled,
                    now_ms,
                );
            }
            if self.posture.is_frozen() {
                let command = args_map.get("command").and_then(|v| v.as_str());
                let read_cmds = crate::tool_mutation_inventory::frozen_read_commands("memory")
                    .unwrap_or(&[]);
                let is_read = command.map_or(false, |c| read_cmds.contains(&c));
                if !is_read {
                    return Ok(serde_json::json!({
                        "content": [{"type": "text", "text": EstatePosture::refusal_message_for_command("memory", command)}],
                        "isError": true
                    }));
                }
            }
            self.mode_session_state.record_call("memory", None);
            return crate::memory_adapter::dispatch_memory(
                &args_map,
                &self.registry,
                self.memory_tool_enabled,
                now_ms,
            );
        }

        // Transform phase: run before decode so a hook can remove or add a key
        // before the strict argument decoder sees the arguments.  In production,
        // pre_decode_registrations holds the mode concern's transform hook (strips
        // the `mode` global modifier, injects sticky recall `answer` for
        // moot_memory_search).  Test code that replaces pre_decode_registrations
        // entirely still works because the field is pub — the replacement overrides
        // production hooks.  Construction fails only on duplicate concern names or
        // positions — programmer errors in the injected list — so expect is used.
        // `clone_transform_only` copies the Arc-wrapped hook, leaving ingress and
        // egress None — only the transform phase is exercised here.
        let transform_chain = crate::v2::call_chain::V2CallChain::new(
            self.pre_decode_registrations
                .iter()
                .map(|r| r.clone_transform_only())
                .collect(),
        ).expect("pre_decode_registrations: duplicate concern name or position");
        let transform_outcome = transform_chain.run_transform(
            name,
            JsonValue::Object(args_map.clone()),
        );
        // On error the prior arguments carry forward; the outcome always yields
        // the best available set of arguments.
        // Extract the BTreeMap from the transform outcome, falling back to the
        // original args when the transform returned a non-object value.
        let effective_args = match transform_outcome.arguments {
            JsonValue::Object(m) => m,
            _ => args_map.clone(),
        };
        let mode_declaration = crate::v2::chain_registry::aria_v2_global_mode_declaration(
            name,
            &args_map,
        );

        // Surface admission: decode the typed v2 request before frozen policy
        // is evaluated.  The decoder receives the transform-phase output so a
        // pre-decode hook can strip a key the strict decoder rejects.
        // A name absent from the v2 catalog is rejected here with METHOD_NOT_FOUND.
        if let Some(request) = self.surface.decode(name, &effective_args)? {
            if let Some(refusal) = self.posture.frozen_refusal(name) {
                return Ok(crate::v2::render::refusal(
                    name,
                    &refusal,
                    &crate::v2::render::V2ResultMeta::incomplete(
                        &self.build_serial,
                        self.surface.capability_digest(),
                        crate::v2::operation::V2OperationEffect::Write,
                    ),
                ));
            }
            // Apply provisioned modes preferences on the first tool call of
            // this session. The once-guard (configured_from_estate bit) lives
            // inside ModeSessionState::apply_preferences. Falls back to spec
            // defaults (sticky_enabled=true, coaching_calls=25) when the
            // estate carries no manifest key or the coordinator lock fails.
            if !self.mode_session_state.is_configured_from_estate() {
                let manifest = self.registry.coord
                    .lock()
                    .ok()
                    .and_then(|coord| {
                        coord.provisioned_modes_config(&self.registry.default.handle).ok()
                    })
                    .unwrap_or_default();
                self.mode_session_state
                    .apply_preferences(manifest.sticky_enabled, manifest.coaching_calls);
            }

            // Build the per-call chain from the production factory.
            //
            // Construction fails only on a duplicate concern name or position —
            // both programmer errors in this hard-coded list. `expect` follows
            // the same infallible-programmer-error convention used elsewhere in
            // this codebase (e.g. capability_digest construction).
            //
            // The record (ingress) chain runs after the frozen guard so the
            // session counter does not advance on frozen refusals (which return
            // above) or on decode failures (which return before this branch).
            // The transform phase ran before decode; counting runs here because
            // a refused call is not a call.
            //
            // The request is cloned for the egress closure capture. The original
            // is moved into surface::execute below; the clone carries the decoded
            // argument data the coaching engine needs to check triggers (e.g.
            // query length for moot_memory_search).
            let chain = crate::v2::call_chain::V2CallChain::new(
                crate::v2::chain_registry::aria_v2_production_registrations(
                    request.clone(),
                    Arc::clone(&self.mode_session_state),
                    mode_declaration,
                )
            ).expect("chain construction fails only on programmer error in hard-coded registrations");

            // Record phase: the coaching hook calls record_call on admitted,
            // decoded calls.  Refused and decode-failed calls both return before
            // this point.  The ingress outcome is threaded to run_egress so each
            // concern's optional ingress-state is delivered to its egress hook.
            let ingress_outcome = chain.run_ingress(name, JsonValue::Object(effective_args.clone()));

            let now_millis = crate::dispatch::bench_clock_now();
            // The write replies tell an omitted argument from a sent one by
            // this object, the arguments the decoder read.
            let arguments = serving_lib::to_sj(JsonValue::Object(effective_args.clone()));
            let result = crate::surface::execute(
                &self.surface,
                self.posture,
                request,
                &arguments,
                &self.registry,
                &self.sensitivity_ledger,
                &self.ledger,
                &self.vault_ledger,
                self.monitoring_control.as_deref(),
                &self.build_serial,
                now_millis,
                self.reference_expansion_limits,
                &self.version_skew,
                self.update_advisory.as_ref(),
            )?;

            // Egress: hint injection and periodic coaching block run inside the
            // coaching egress transform (see chain_registry.rs). The chain halts
            // at the first gate that fires; no gate registers in production.
            let egress_outcome = chain.run_egress(name, result, &ingress_outcome);
            return Ok(egress_outcome.result);
        }

        // No tool matched the v2 catalog — surface.decode() already returns
        // METHOD_NOT_FOUND for unknown names; this branch is a safety net for
        // any gap between SelectedSurface::accepted_arg_keys
        // (surface/selected_surface_impl.rs) and the match arms in decode().
        Err(crate::surface::unknown_tool(name))
    }
}
