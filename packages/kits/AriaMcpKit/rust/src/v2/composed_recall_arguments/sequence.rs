use cognition_kit::composed_recall::ComposedSequence;
use genius_locus_kit::composed_recall_operators::{SequenceKey, SplitRule, UnitOrder};

use serving_lib::JsonValue;
use crate::v2::codec::V2DecodeResult;

use super::defaults;
use super::kind::kind;
use super::optional_bool::optional_bool;
use super::optional_string::optional_string;
use super::positive::positive;
use super::refuse::refuse;
use super::refuse_allowed::refuse_allowed;
use super::single_key::single_key;
use super::strict_object::strict_object;

// MARK: - Sequence

/// The sequence slot: `key` (required), `split`, `unit_order`, `newest_first`.
pub(super) fn sequence(value: &JsonValue) -> V2DecodeResult<ComposedSequence> {
    let object = strict_object(value, "sequence", &["key", "split", "unit_order", "newest_first"])?;
    let key = match object.get("key") {
        None => return Err(refuse("sequence.key", "is required")),
        Some(JsonValue::String(raw)) if raw == "event_time" => SequenceKey::EventTime {},
        Some(value @ JsonValue::Object(_)) => {
            let (_, kind_value) = single_key(value, "sequence.key", &["chain_position"])?;
            SequenceKey::ChainPosition { kind: kind(kind_value, "sequence.key.chain_position")? }
        }
        Some(_) => return Err(refuse("sequence.key", "must be \"event_time\" or {\"chain_position\": <kind>}")),
    };
    let split = match object.get("split") {
        None => defaults::SPLIT,
        Some(JsonValue::String(raw)) if raw == "whole" => SplitRule::Whole {},
        Some(JsonValue::String(raw)) if raw == "room_change" => SplitRule::RoomChange {},
        Some(value @ JsonValue::Object(_)) => {
            let (name, body) = single_key(value, "sequence.split", &["time_gap", "chain_break"])?;
            if name == "time_gap" {
                SplitRule::TimeGap { seconds: positive(body, "sequence.split.time_gap")? }
            } else {
                SplitRule::ChainBreak { kind: kind(body, "sequence.split.chain_break")? }
            }
        }
        Some(_) => {
            return Err(refuse(
                "sequence.split",
                "must be \"whole\", \"room_change\", {\"time_gap\": <seconds>} or {\"chain_break\": <kind>}",
            ))
        }
    };
    let unit_order = match optional_string(object, "unit_order", "sequence.unit_order")? {
        None => defaults::UNIT_ORDER,
        Some("first_time") => UnitOrder::FirstTime,
        Some("last_time") => UnitOrder::LastTime,
        Some(_) => {
            return Err(refuse_allowed("sequence.unit_order", "must be one of: first_time, last_time", &["first_time", "last_time"]))
        }
    };
    let newest_first = optional_bool(object, "newest_first", "sequence.newest_first")?.unwrap_or(defaults::NEWEST_FIRST);
    Ok(ComposedSequence { key, split, unit_order, newest_first })
}
