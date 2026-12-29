//! ContextDistillConverter: converter identity layer from distill_plus_converter.py.
//!
//! The converter enum is the harness-facing identity token that lets
//! downstream consumers route outputs without inspecting content.
//! The strings returned by this module are:
//!   converter_version: "distill-plus-v1" (Python CONVERTER_VERSION)
//!   ruleset_version:   "complete-form-visible-v6" (CompleteFormV6)
//!                      "intent-span-v23.2-attributed-prose" (IntentSpanV23Attributed)
//! Python's RULESET_VERSION ("mechanical-v8-scoring-corrections") labels every
//! candidate other than the three intent-span candidates. No variant here returns
//! it, and the CompleteFormV6 ruleset string differs from it.
//!
//! CompleteFormV6 is the complete-content renderer; IntentSpanV23Attributed
//! is the explicit attributed recipe. "intent-span-v22-authority-closure" is not
//! a converter value: the selection layer emits it as
//! `selection_details.intent_span_version` (selection/intent_span_selection_with_budget.rs).

mod context_distill_converter;
mod context_distill_converter_impl;

pub use context_distill_converter::ContextDistillConverter;
