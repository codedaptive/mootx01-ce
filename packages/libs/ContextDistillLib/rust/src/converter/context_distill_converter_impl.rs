//! `ContextDistillConverter`'s identity strings: id, converter, ruleset and schema versions.

use super::context_distill_converter::ContextDistillConverter;

impl ContextDistillConverter {
    /// Stable composite identifier for this converter.
    ///
    /// CompleteFormV6: `"complete-form@complete-form-visible-v6"`.
    /// Mirrors Python: `f"{candidate}@{candidate_ruleset}"`.
    pub fn id(&self) -> &'static str {
        match self {
            Self::CompleteFormV6 => "complete-form@complete-form-visible-v6",
            Self::IntentSpanV23Attributed =>
                "intent-span-v23-attributed@intent-span-v23.2-attributed-prose",
        }
    }

    /// The `converter_version` string embedded in output records.
    ///
    /// Always `"distill-plus-v1"` for all current converters.
    pub fn converter_version(&self) -> &'static str {
        match self {
            Self::CompleteFormV6
                | Self::IntentSpanV23Attributed => "distill-plus-v1",
        }
    }

    /// The `ruleset_version` string embedded in output records.
    ///
    /// CompleteFormV6 returns the literal `"complete-form-visible-v6"`, which equals
    /// `complete_content::VERSION`. IntentSpanV23Attributed returns the literal
    /// `"intent-span-v23.2-attributed-prose"`, the value of Python's
    /// INTENT_SPAN_V23_ATTRIBUTED_VERSION.
    pub fn ruleset_version(&self) -> &'static str {
        match self {
            Self::CompleteFormV6 => "complete-form-visible-v6",
            Self::IntentSpanV23Attributed => "intent-span-v23.2-attributed-prose",
        }
    }

    /// The `schema_version` integer embedded in output records.
    ///
    /// Always `1` for all current converters.
    /// Mirrors Python `"schema_version": 1`.
    pub fn schema_version(&self) -> u32 {
        match self {
            Self::CompleteFormV6
                | Self::IntentSpanV23Attributed => 1,
        }
    }
}
