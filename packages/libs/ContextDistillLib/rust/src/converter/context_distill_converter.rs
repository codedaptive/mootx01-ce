//! `ContextDistillConverter`: the converter identity enum.

use serde::{Deserialize, Serialize};

/// Identifies which converter produced a distillation record.
///
/// Mirrors the Python CONVERTER_VERSION and INTENT_SPAN_V23_ATTRIBUTED_VERSION
/// constants in distill_plus_converter.py.  The enum is harness-facing; values
/// are stable identifiers, not implementation details.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextDistillConverter {
    /// Complete-content format compaction; no passage selection or ordering.
    CompleteFormV6,

    /// The intent-span@v23.2 attributed peer-dialogue converter.
    ///
    /// Keeps the v22 authority-closure selection and adds strict named-peer
    /// transcript detection. Selected peer turns render as
    /// attributed prose. Selection details carry a `rendering` key with value
    /// `"inline-attributed-prose"` when peer mode fires, `"source-exact"` otherwise.
    IntentSpanV23Attributed,
}
