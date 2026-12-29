use std::sync::Arc;

use serving_lib::JsonValue;
use crate::mode_registry::ModeDeclaration;
use crate::mode_session_state::ModeSessionState;
use crate::surface::SurfaceRequest;
use crate::v2::call_chain::{IngressHook, TransformHook, V2ChainRegistration, V2EgressHook};

use super::{EGRESS_COACHING, EGRESS_MODE, INGRESS_COACHING, INGRESS_MODE};

// MARK: - Production registration factory

/// Build the post-decode production chain registrations for one v2 call.
///
/// Called per call: the egress hook captures the decoded request and an
/// `Arc`-clone of the session state, both of which vary per call.
///
/// Four registrations are returned:
///   - `"mode"`: ingress at position 5, egress at position 20.
///   - `"coaching"`: ingress at position 10, egress at position 10.
///   - `"report_withheld"`: conditional metadata egress at position 30.
///   - `"structured_text"`: trailing structured-payload text block, egress at position 40.
///
/// **Ingress order** (5 before 10): the mode ingress returns the call-local
/// declaration's `unknown_hint`, then coaching records that same declaration.
///
/// **Egress order** (10 before 20): coaching hint fires first; mode hint appends
/// after it.
///
/// Construction can only fail on a duplicate concern name or a duplicate
/// position, both programmer errors in this hard-coded list.  Use
/// `V2CallChain::new(...).expect(...)` at the call site.
///
/// # Parameters
///
/// * `request` — The decoded [`SurfaceRequest`] for this call.  Consumed into
///   the egress closure so the coaching engine can inspect argument data.
/// * `mss` — Shared session state.  An `Arc`-clone per concern satisfies the
///   `'static` bound on the hook function pointers.
pub(crate) fn aria_v2_production_registrations(
    request: SurfaceRequest,
    mss: Arc<ModeSessionState>,
    mode_declaration: Option<ModeDeclaration>,
) -> Vec<V2ChainRegistration> {

    // MARK: Mode ingress hook (position 5)
    //
    // Reads the call-local declaration and returns its `unknown_hint` text. The mode
    // egress hook at position 20 receives this state and calls `apply_hint`.
    //
    let mode_declaration_for_hint = mode_declaration.clone();
    let mode_ingress: IngressHook = Box::new(move |_tool_name, arguments| {
        // Per-concern state: bare unknown_hint text as an in-house JsonValue::String,
        // or None.  render::apply_hint adds the "hint: " prefix — pass bare text here.
        let state: Option<JsonValue> = mode_declaration_for_hint
            .as_ref()
            .and_then(|d| d.unknown_hint())
            .map(JsonValue::String);
        Ok((arguments, state))
    });

    // MARK: Mode egress hook (position 20)
    //
    // Applies the unknown-mode hint to the result when per-concern state is
    // present.  Recognised modes (e.g. Recall=Auto) have no unknown_hint so
    // this hook is a no-op for them.  Never fires on error results
    // (render::apply_hint re-checks isError for safety).
    let mode_egress: TransformHook = Box::new(|_tool_name, result, state| {
        let hint = state
            .and_then(|s| s.as_str())
            .map(|s| s.to_owned());
        let result = match hint {
            Some(h) => crate::v2::render::apply_hint(result, &h),
            None => result,
        };
        Ok(result)
    });

    // MARK: Coaching ingress (record) hook (position 10)
    //
    // Records the call-local declaration so sticky state and counters are
    // updated for this call only.
    //
    // Counting runs here because a refused or decode-failed call is not a call.
    // The transform phase runs before decode and must not advance the counter.
    let mss_ingress = Arc::clone(&mss);
    let ingress: IngressHook = Box::new(move |tool_name, arguments| {
        mss_ingress.record_call(tool_name, mode_declaration.as_ref());
        Ok((arguments, None))
    });

    // MARK: Coaching egress hook (position 10, transform — not a gate)
    //
    // Order:
    //   1. Hint injection: coaching_hint → apply_hint.  Suppressed on
    //      isError:true results by coaching_hint (§12.5).
    //   2. Periodic block: should_coach → snapshot → render_block
    //      → apply_coaching_block.  Applied to all results including error
    //      results.
    //
    // `should_coach` is called AFTER `record_call` (ordering contract in
    // mode_session_state.rs), which is satisfied because ingress runs first.
    let mss_egress = Arc::clone(&mss);
    let egress: TransformHook = Box::new(move |_tool_name, result, _state| {
        let result = if let Some(hint) = crate::v2::coach::coaching_hint(&request, &result) {
            crate::v2::render::apply_hint(result, &hint)
        } else {
            result
        };
        let result = if mss_egress.should_coach() {
            let snap = mss_egress.snapshot();
            crate::v2::render::apply_coaching_block(result, &crate::periodic_coach::render_block(&snap))
        } else {
            result
        };
        Ok(result)
    });

    vec![
        V2ChainRegistration::new("mode")
            .with_ingress(INGRESS_MODE, mode_ingress)
            .with_egress(EGRESS_MODE, V2EgressHook::Transform(mode_egress)),
        V2ChainRegistration::new("coaching")
            .with_ingress(INGRESS_COACHING, ingress)
            .with_egress(EGRESS_COACHING, V2EgressHook::Transform(egress)),
        V2ChainRegistration::new("report_withheld").with_egress(30,
            V2EgressHook::Transform(Box::new(|_, result, _| Ok(crate::v2::report_withheld::egress(result))))),
        // Last: the serialized structured payload as a trailing text block, so
        // a text-only client (Claude Desktop) receives the whole answer. Runs
        // after redaction so the block never carries what egress withheld.
        V2ChainRegistration::new("structured_text").with_egress(40,
            V2EgressHook::Transform(Box::new(|_, result, _| Ok(crate::v2::render::append_structured_text(result))))),
    ]
}
