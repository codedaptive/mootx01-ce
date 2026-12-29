use std::collections::BTreeSet;

use crate::error::VaultKitError;
use locus_kit::tunnel_operational::TunnelKind;

use super::err::err;
use super::json_value_helpers::string_or_type;
use super::JsonSeedTunnel;

// Closed key vocabulary (rigid schema: unknown keys are hard errors,
// because a misspelled optional key silently changing an estate is exactly
// the partial-damage class this lane exists to eliminate).
const TUNNEL_KEYS: [&str; 4] = ["from", "to", "kind", "label"];

/// Tunnel kind vocabulary rendered into the unknown-kind error message.
const TUNNEL_KIND_VOCABULARY: &str = "supersedes, references, blocks, validates, contradicts, \
     derivesFrom, covers, elaborates, respondsTo, parent";

pub(super) fn parse_tunnel(
    element: &serde_json::Value,
    index: usize,
    record_ids: &BTreeSet<String>,
) -> Result<JsonSeedTunnel, VaultKitError> {
    let object = element
        .as_object()
        .ok_or_else(|| err(format!("tunnel[{index}]: must be a JSON object")))?;
    let at = format!("tunnel[{index}]");
    if let Some(unknown) = object.keys().find(|k| !TUNNEL_KEYS.contains(&k.as_str())) {
        return Err(err(format!(
            "{at}: unknown key \"{unknown}\" — schema v1 tunnel keys are from, to, kind, label"
        )));
    }
    let from = match object.get("from").and_then(|v| v.as_str()) {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => return Err(err(format!("{at}: from is missing or empty"))),
    };
    if !record_ids.contains(&from) {
        return Err(err(format!(
            "{at}: from \"{from}\" does not resolve to a record id in this file"
        )));
    }
    let to = match object.get("to").and_then(|v| v.as_str()) {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => return Err(err(format!("{at}: to is missing or empty"))),
    };
    if !record_ids.contains(&to) {
        return Err(err(format!(
            "{at}: to \"{to}\" does not resolve to a record id in this file"
        )));
    }
    let kind = match object
        .get("kind")
        .and_then(|v| v.as_str())
        .and_then(tunnel_kind_from_label)
    {
        Some(k) => k,
        None => {
            return Err(err(format!(
                "{at}: unknown kind \"{}\" (valid: {TUNNEL_KIND_VOCABULARY})",
                string_or_type(object.get("kind"))
            )))
        }
    };
    let label: Option<String> = if object.contains_key("label") {
        match object.get("label").and_then(|v| v.as_str()) {
            Some(s) if !s.is_empty() => Some(s.to_string()),
            _ => {
                return Err(err(format!(
                    "{at}: label is empty (omit it to use the generated default)"
                )))
            }
        }
    } else {
        None
    };
    Ok(JsonSeedTunnel {
        from,
        to,
        kind,
        label,
    })
}

/// Tunnel kind labels — the full closed `TunnelKind` vocabulary, spelled
/// as schema v1 specifies (the canonical spelling).
fn tunnel_kind_from_label(label: &str) -> Option<TunnelKind> {
    match label {
        "supersedes" => Some(TunnelKind::Supersedes),
        "references" => Some(TunnelKind::References),
        "blocks" => Some(TunnelKind::Blocks),
        "validates" => Some(TunnelKind::Validates),
        "contradicts" => Some(TunnelKind::Contradicts),
        "derivesFrom" => Some(TunnelKind::DerivesFrom),
        "covers" => Some(TunnelKind::Covers),
        "elaborates" => Some(TunnelKind::Elaborates),
        "respondsTo" => Some(TunnelKind::RespondsTo),
        "parent" => Some(TunnelKind::Parent),
        _ => None,
    }
}
