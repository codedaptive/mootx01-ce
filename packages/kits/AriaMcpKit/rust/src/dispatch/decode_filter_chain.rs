//! `decode_filter_chain`: the recall filter named by a `filter` argument.

use std::collections::BTreeMap;
use crate::dispatch::optional_string;
use serving_lib::{JSONRPCError, JSONRPCErrorCode, JsonValue};

/// Decode the recall filter from an optional `filter` argument.
/// Omitted filter means ordinary recall: LocusKit inserts state/trust/sensitivity
/// defaults, but no confirmation constraint.
pub fn decode_filter_chain(
    args: &BTreeMap<String, JsonValue>,
) -> Result<Vec<locus_kit::filter::Filter>, JSONRPCError> {
    use locus_kit::drawer_operational::DrawerFeatureFlags;
    use locus_kit::filter::Filter;
    match optional_string(args, "filter")? {
        None => Ok(vec![]),
        Some("unconfirmed") => Ok(vec![Filter::Unconfirmed]),
        Some("userConfirmed") => Ok(vec![Filter::UserConfirmed]),
        Some("exportable") => Ok(vec![Filter::Exportable]),
        Some("contained") => Ok(vec![Filter::Contained]),
        Some("currentlyBelieve") => Ok(vec![Filter::CurrentlyBelieve]),
        // isPinned filter: constrains recall to user-pinned drawers (bit 16).
        // Uses the container-fingerprint pruning path (.HasFeatureFlag is the
        // only prunable filter case; containers whose OR-fingerprint lacks bit 16
        // are pruned).
        Some("pinned") => Ok(vec![Filter::HasFeatureFlag(DrawerFeatureFlags::IS_PINNED)]),
        // hasLinks filter: constrains recall to drawers with links/citations
        // (bit 15). Used by grounded synthesis for citation-scoped synthesis.
        Some("hasLinks") => Ok(vec![Filter::HasFeatureFlag(DrawerFeatureFlags::HAS_LINKS)]),
        Some(unknown) => Err(JSONRPCError::new(
            JSONRPCErrorCode::INVALID_PARAMS,
            format!("Unknown filter: {unknown}"),
        )),
    }
}
