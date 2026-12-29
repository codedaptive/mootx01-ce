//! `ConflictRuleRegistry`: the dimension-keyed rule registry.

use std::collections::BTreeMap;

use super::ConflictRule;

/// Dimension-keyed rule registry. `rule_for_dimension` returns None for a
/// dimension with no registered rule, which is the spec's `UnknownRule`
/// case (SUBSTRATEML_SPEC §5.27, Registered dimensions). None never proves
/// a contradiction.
pub struct ConflictRuleRegistry {
    pub(super) by_dimension: BTreeMap<String, ConflictRule>,
}
