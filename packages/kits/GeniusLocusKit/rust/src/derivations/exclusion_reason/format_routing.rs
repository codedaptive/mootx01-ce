// format_routing.rs: writes the routing reason around exclusions and selections.

use std::collections::BTreeMap;

use crate::derivations::DerivationCoverage;

use super::ROUTING_V3;

/// The routing reason around an optional v2 reason and non-empty selections.
pub(crate) fn format_routing(exclusions: Option<String>, selections: &BTreeMap<String, DerivationCoverage>) -> String {
    format!("{ROUTING_V3}{}", serde_json::to_string(&(exclusions, selections)).expect("serializable routing receipts"))
}
