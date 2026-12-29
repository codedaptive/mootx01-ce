use cognition_kit::composed_recall::GatherSource;
use locus_kit::tunnel::TunnelReadDirection;
use locus_kit::tunnel_operational::TunnelKind;

use serving_lib::JsonValue;
use crate::v2::codec::{canonical_uuid, decode_uuid, V2DecodeResult};

use super::kind::kind;
use super::optional_positive::optional_positive;
use super::optional_string::optional_string;
use super::refuse::refuse;
use super::refuse_allowed::refuse_allowed;
use super::single_key::single_key;
use super::strict_object::strict_object;
use super::SEARCH_LIMIT_CEILING;

// MARK: - Gather

/// One gather item: exactly one of `{search: …}` or `{chain: …}`.
pub(super) fn source(value: &JsonValue, path: &str) -> V2DecodeResult<GatherSource> {
    let (name, body) = single_key(value, path, &["search", "chain"])?;
    let inner = format!("{path}.{name}");
    if name == "search" {
        let object = strict_object(body, &inner, &["door", "query", "limit"])?;
        let door = optional_string(object, "door", &format!("{inner}.door"))?
            .ok_or_else(|| refuse(&format!("{inner}.door"), "is required"))?;
        if door.trim().is_empty() {
            return Err(refuse(&format!("{inner}.door"), "must not be empty"));
        }
        let query = optional_string(object, "query", &format!("{inner}.query"))?.map(str::to_owned);
        let limit = optional_positive(object, "limit", &format!("{inner}.limit"))?
            .ok_or_else(|| refuse(&format!("{inner}.limit"), "is required"))?;
        if limit > SEARCH_LIMIT_CEILING {
            return Err(refuse(&format!("{inner}.limit"), &format!("must be at most {SEARCH_LIMIT_CEILING}")));
        }
        return Ok(GatherSource::Search { door: door.to_owned(), query, limit });
    }
    let object = strict_object(body, &inner, &["anchor_memory_id", "anchor_memory_ids", "kinds", "direction", "depth"])?;
    let anchor_ids = match (object.get("anchor_memory_id"), object.get("anchor_memory_ids")) {
        (None, None) => return Err(refuse(&format!("{inner}.anchor_memory_id"), "is required (or anchor_memory_ids)")),
        (Some(_), Some(_)) => {
            return Err(refuse(&format!("{inner}.anchor_memory_ids"), "cannot accompany anchor_memory_id; pass one of them"))
        }
        (Some(single), None) => vec![uuid(single, &format!("{inner}.anchor_memory_id"))?],
        (None, Some(many)) => {
            let items = many.as_array().ok_or_else(|| refuse(&format!("{inner}.anchor_memory_ids"), "must be an array"))?;
            if items.is_empty() {
                return Err(refuse(&format!("{inner}.anchor_memory_ids"), "must not be empty"));
            }
            let mut anchors: Vec<String> = Vec::new();
            for (index, item) in items.iter().enumerate() {
                let anchor = uuid(item, &format!("{inner}.anchor_memory_ids[{index}]"))?;
                if !anchors.contains(&anchor) {
                    anchors.push(anchor);
                }
            }
            anchors
        }
    };
    let kind_items = match object.get("kinds") {
        None => return Err(refuse(&format!("{inner}.kinds"), "is required")),
        Some(value) => value.as_array().ok_or_else(|| refuse(&format!("{inner}.kinds"), "must be an array"))?,
    };
    if kind_items.is_empty() {
        return Err(refuse(&format!("{inner}.kinds"), "must not be empty"));
    }
    // Kinds are kept once each, in the order given.
    let mut kinds: Vec<TunnelKind> = Vec::new();
    for (index, item) in kind_items.iter().enumerate() {
        let kind = kind(item, &format!("{inner}.kinds[{index}]"))?;
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    let direction = match optional_string(object, "direction", &format!("{inner}.direction"))? {
        None => return Err(refuse(&format!("{inner}.direction"), "is required")),
        Some("outgoing") => TunnelReadDirection::Outgoing,
        Some("incoming") => TunnelReadDirection::Incoming,
        Some("both") => TunnelReadDirection::Both,
        Some(_) => {
            return Err(refuse_allowed(
                &format!("{inner}.direction"),
                "must be one of: outgoing, incoming, both",
                &["outgoing", "incoming", "both"],
            ))
        }
    };
    let depth = optional_positive(object, "depth", &format!("{inner}.depth"))?
        .ok_or_else(|| refuse(&format!("{inner}.depth"), "is required"))?;
    Ok(GatherSource::Chain { anchor_ids, kinds, direction, depth })
}

fn uuid(value: &JsonValue, path: &str) -> V2DecodeResult<String> {
    let raw = value.as_str().ok_or_else(|| refuse(path, "must be a memory UUID"))?;
    decode_uuid(raw, &format!("$.{path}"))
        .map(canonical_uuid)
        .map_err(|_| refuse(path, "must be a memory UUID"))
}
