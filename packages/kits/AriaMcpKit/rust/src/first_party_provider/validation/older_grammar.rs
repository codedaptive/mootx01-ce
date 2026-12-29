//! The grammars of the older admitted tuples: 1.2.0, 1.1.0 and 1.0.0.

use serde_json::{Map, Value};

use crate::v2::codec::{V2DecodeResult, V2InvalidArgument};

use super::super::contract_identity::{
    ADDITIONS_INTRODUCED_VERSION, EXPORTABLE_INTRODUCED_VERSION, REVIEW_INTRODUCED_VERSION,
};
use super::super::{CONTRACT_VERSION, LEGACY_CONTRACT_VERSION, PRIOR_CONTRACT_VERSION};

pub(super) fn check_older_grammar(
    name: &str,
    properties: &Map<String, Value>,
    arguments: &Map<String, Value>,
    contract_version: &str,
) -> V2DecodeResult<()> {
    if contract_version != *CONTRACT_VERSION && name == "moot_fact_search" && arguments.contains_key("filter") {
        return Err(V2InvalidArgument::new(
            "filter",
            format!("filter on moot_fact_search requires FirstPartyProvider {REVIEW_INTRODUCED_VERSION}"),
        )
        .correction(format!("Send contract_version {REVIEW_INTRODUCED_VERSION} to use the review-state filter.")));
    }
    if (contract_version == *PRIOR_CONTRACT_VERSION || contract_version == *LEGACY_CONTRACT_VERSION)
        && name == "moot_memory_list"
        && arguments.get("filter").and_then(Value::as_str) == Some("exportable")
    {
        return Err(V2InvalidArgument::new(
            "filter",
            format!("filter 'exportable' requires FirstPartyProvider {EXPORTABLE_INTRODUCED_VERSION}"),
        )
        .allowed(["missing_subject".to_owned()])
        .correction(format!(
            "Send contract_version {EXPORTABLE_INTRODUCED_VERSION} to use the exportable filter, or use 'missing_subject'."
        )));
    }
    if contract_version != *LEGACY_CONTRACT_VERSION {
        return Ok(());
    }
    let additions = legacy_additions(name);
    let mut newer: Vec<&str> = arguments.keys().map(String::as_str).filter(|key| additions.contains(key)).collect();
    newer.sort_unstable();
    if !newer.is_empty() {
        return Err(V2InvalidArgument::new(
            "arguments",
            format!("Argument(s) {} require FirstPartyProvider {ADDITIONS_INTRODUCED_VERSION}.", newer.join(", ")),
        )
        .allowed(properties.keys().filter(|key| !additions.contains(&key.as_str())).cloned())
        .correction(format!(
            "Upgrade the caller to FirstPartyProvider {ADDITIONS_INTRODUCED_VERSION} or remove the unsupported argument."
        )));
    }
    if name == "moot_move_memory" && !arguments.contains_key("wing") {
        return Err(V2InvalidArgument::new("wing", "Missing required argument 'wing'."));
    }
    Ok(())
}

/// The arguments 1.1.0 added to each operation.
fn legacy_additions(name: &str) -> &'static [&'static str] {
    match name {
        "moot_memory_search" | "moot_recall_precise" => &["filter"],
        "moot_fact_search" => &["source_id_exact", "subject_exact"],
        "moot_update_memory" | "moot_withdraw_memory" | "moot_confirm_memory" | "moot_retire_fact" => &["id"],
        "moot_erase_memory" => &["id", "confirmed"],
        "moot_move_memory" => &["id", "location"],
        "moot_review_tunnel" => &["verdict"],
        _ => &[],
    }
}
