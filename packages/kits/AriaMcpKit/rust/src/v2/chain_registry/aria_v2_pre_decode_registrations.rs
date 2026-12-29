use std::sync::Arc;

use serving_lib::JsonValue;
use crate::mode_session_state::ModeSessionState;
use crate::v2::call_chain::{PreDecodeHook, V2ChainRegistration};

use super::operation_owns_mode::operation_owns_mode;
use super::TRANSFORM_RESERVED;

// MARK: - Pre-decode registration factory

/// Build the pre-decode (transform-phase) chain registrations for the v2 dispatcher.
///
/// Called once, when the `Dispatcher` is constructed; `Dispatcher::tools_call`
/// runs them before the surface decoder. These registrations carry ONLY transform hooks; no ingress or egress
/// hooks are present.
///
/// The mode concern's transform hook performs two jobs, in order:
///   1. **Recall answer injection:** when `answer` is absent and the tool is
///      `moot_memory_search` and the session has a sticky Recall variant, injects
///      the variant's answer-mode raw value as the `answer` arg before decode.
///      Per-call explicit `answer` always wins — injection only fires when absent.
///   2. **Mode arg stripping:** strips the `mode` global modifier so the strict
///      decoder never sees it, unless the operation owns `mode` in its
///      `input_schema` (collision). The dispatcher parses the declaration from
///      the original arguments and carries it into the post-decode registrations.
///
/// # Parameters
///
/// * `mss` — Shared session state.  An `Arc`-clone per registration satisfies the
///   `'static` bound on the hook function pointer.
pub(crate) fn aria_v2_pre_decode_registrations(
    mss: Arc<ModeSessionState>,
) -> Vec<V2ChainRegistration> {

    // MARK: Mode transform hook (position 1)
    //
    // Two responsibilities (in order):
    //   1. Recall answer injection for moot_memory_search.
    //   2. Mode arg stripping.
    let mss_transform = Arc::clone(&mss);
    let transform: PreDecodeHook = Arc::new(move |tool_name: &str, mut arguments| {
        // --- Recall answer injection ---
        // Per-call explicit `answer` always wins.  Only inject when the key is
        // absent, the tool is moot_memory_search, and a sticky Recall variant is set.
        if tool_name == "moot_memory_search" {
            // Mutate the in-house JsonValue::Object map directly via pattern match.
            // JsonValue does not expose as_object_mut(); we destructure instead.
            if let JsonValue::Object(ref mut args_obj) = arguments {
                if !args_obj.contains_key("answer") {
                    if let Some(answer_mode) = mss_transform.sticky_recall_answer_mode() {
                        args_obj.insert(
                            "answer".to_owned(),
                            JsonValue::String(answer_mode.to_owned()),
                        );
                    }
                }
            }
        }

        // --- Mode arg stripping ---
        // Ownership is read at runtime from crate::v2::catalog::selected_registry() —
        // the v2 registry.  Currently five operations declare `mode` in their v2
        // input_schema: moot_recall_shaped, moot_lens_partial_cue, moot_reclassify_fdc,
        // moot_palace_import, moot_vault_import.  An operation added later that declares `mode` is excluded here
        // automatically, without a code change.  Keys for owning operations are left untouched.
        if arguments.as_object().and_then(|args| args.get("mode")).is_some() {
            if !operation_owns_mode(tool_name) {
                // Strip the global modifier so the strict decoder never sees it.
                // Pattern-match directly on JsonValue::Object — no as_object_mut().
                if let JsonValue::Object(ref mut args_obj) = arguments {
                    args_obj.remove("mode");
                }
            }
        }
        Ok(arguments)
    });

    vec![
        V2ChainRegistration::new("mode")
            .with_transform(TRANSFORM_RESERVED, transform),
        V2ChainRegistration::new("report_withheld").with_transform(2, Arc::new(|_, mut arguments| {
            if let JsonValue::Object(ref mut args) = arguments {
                crate::v2::report_withheld::configure(args.remove("report_withheld"));
            }
            Ok(arguments)
        })),
        // `chest_diversity` (ARIA_MCP_INTERFACE.md § 3.2, Global modifiers): stripped here so the strict decoder
        // never sees it; the recall operations read `chest_diversity::value()`
        // and pass it to GLK as the request's `chest_diversity` override.
        V2ChainRegistration::new("chest_diversity").with_transform(3, Arc::new(|_, mut arguments| {
            if let JsonValue::Object(ref mut args) = arguments {
                crate::v2::chest_diversity::configure(args.remove("chest_diversity"));
            }
            Ok(arguments)
        })),
        // `start_date` / `end_date`: the universal event-time
        // window, stripped here so the strict decoder never sees either key; the
        // row-returning operations read it through `event_window` and AND it
        // into their frame as EventAfter / EventBefore before the fetch.
        V2ChainRegistration::new("event_window").with_transform(4, Arc::new(|_, mut arguments| {
            if let JsonValue::Object(ref mut args) = arguments {
                crate::v2::event_window::configure(
                    args.remove(crate::v2::event_window::START_KEY),
                    args.remove(crate::v2::event_window::END_KEY),
                );
            }
            Ok(arguments)
        })),
    ]
}
