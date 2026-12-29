//! The span rule `split_source` implements.
/// The span rule `split_source` implements: the model lab's reference implementation,
/// `shared/common/spans.py` `SPAN_RULE_VERSION` and the shared vector's `rule`. Both selected-Tiny
/// recipes carry it, so completions made under another split re-extract. The
/// Swift twin is `RuntimeArcticFactSelector.spanRuleVersion`.
pub const SPAN_RULE_VERSION: &str = "arctic-span-split-v2";
