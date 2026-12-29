//! `V2RecallLensRequest::decode`: the request grammar applied before admission.
use std::collections::BTreeMap;

use serving_lib::JsonValue;
use crate::v2::codec::{optional_integer, optional_uuid, strict_object, V2DecodeResult, V2InvalidArgument};

use super::{decode_signal::decode_signal, grammar::grammar, missing_recall_argument::missing_recall_argument, temporal_bound::temporal_bound};
use super::{V2RecallLensOperation, V2RecallLensRequest, V2RecallLensValue};

impl V2RecallLensRequest {
    pub fn decode(operation: V2RecallLensOperation, value: &JsonValue) -> V2DecodeResult<Self> {
        let grammar = grammar(operation);
        let object = strict_object(value, grammar.allowed.iter().copied())?;
        for key in grammar.required {
            // An absent key is missing (no
            // correction); a present null falls to the type check below.
            if !object.contains_key(*key) {
                return Err(missing_recall_argument(key));
            }
        }
        let estate_id = optional_uuid(object, "estate_id")?;
        let mut values = BTreeMap::new();
        for key in grammar.strings {
            if let Some(value) = object.get(*key) {
                let string = value.as_str().ok_or_else(|| crate::v2::codec::invalid_scalar(key, "string"))?;
                values.insert(
                    (*key).to_owned(),
                    V2RecallLensValue::String(string.to_owned()),
                );
            }
        }
        for key in grammar.positive_integers {
            if let Some(value) = optional_integer(object, key)? {
                let value = usize::try_from(value)
                    .ok()
                    .filter(|value| *value >= 1)
                    .ok_or_else(|| {
                        V2InvalidArgument::new(
                            format!("$.{key}"),
                            format!("Argument '{key}' must be an integer at least 1."),
                        )
                    })?;
                values.insert((*key).to_owned(), V2RecallLensValue::Integer(value));
            }
        }
        // A present null is a wrong type (a string is expected).
        for key in grammar.uuids {
            if let Some(uuid) = crate::v2::codec::optional_uuid(object, key)? {
                values.insert((*key).to_owned(), V2RecallLensValue::Uuid(uuid));
            }
        }
        for key in grammar.arrays {
            if let Some(value) = object.get(*key) {
                let array = value.as_array().ok_or_else(|| {
                    V2InvalidArgument::new(format!("$.{key}"), format!("Argument '{key}' must be an array."))
                })?;
                values.insert((*key).to_owned(), V2RecallLensValue::Array(array.to_vec()));
            }
        }
        for key in grammar.bools {
            if let Some(value) = object.get(*key) {
                let value = match value {
                    JsonValue::Bool(value) => *value,
                    _ => return Err(crate::v2::codec::invalid_scalar(key, "boolean")),
                };
                values.insert((*key).to_owned(), V2RecallLensValue::Bool(value));
            }
        }
        // Normalize temporal bounds before the selected estate is admitted.
        // Common start_date / end_date windows remain lazy runner validation.
        if operation == V2RecallLensOperation::RecallTemporal {
            for key in ["from", "to"] {
                if let Some(V2RecallLensValue::String(raw)) = values.get(key) {
                    if let Some(bound) = temporal_bound(Some(raw), key)? {
                        values.insert(key.to_owned(), V2RecallLensValue::String(bound));
                    }
                }
            }
        }
        // Validate mode enum value for moot_lens_partial_cue at decode time so
        // an unknown value produces an INVALID_PARAMS transport fault rather than
        // a generic operational refusal at execution time.
        if operation == V2RecallLensOperation::LensPartialCue {
            if let Some(V2RecallLensValue::String(mode)) = values.get("mode") {
                match mode.as_str() {
                    "feelsLike" | "aboutThis" | "fromThen" => {}
                    _ => return Err(V2InvalidArgument::new(
                        "$.mode",
                        "Argument 'mode' must be one of: feelsLike, aboutThis, fromThen.",
                    )
                    .allowed(["feelsLike".to_owned(), "aboutThis".to_owned(), "fromThen".to_owned()])
                    .correction("Use \"feelsLike\", \"aboutThis\", or \"fromThen\".")),
                }
            }
        }
        // The composed door's nested grammar is decoded in full at admission,
        // so a bad slot is an invalid-params fault naming its path, as every
        // other argument is.
        if operation == V2RecallLensOperation::RecallComposed {
            let config = crate::v2::composed_recall_arguments::decode_config(object)?;
            values.insert("composed".to_owned(), V2RecallLensValue::Composed(Box::new(config)));
        }
        if operation == V2RecallLensOperation::RecallShaped {
            // Room names repeat across wings, so a room alone names no single
            // place: `room` is admitted only beside the `wing` it sits in.
            if let Some(V2RecallLensValue::String(room)) = values.get("room") {
                if room.trim().is_empty() {
                    return Err(V2InvalidArgument::new("$.room", "Argument 'room' must not be empty."));
                }
                if !matches!(values.get("wing"), Some(V2RecallLensValue::String(_))) {
                    return Err(V2InvalidArgument::new("$.room", "Argument 'room' requires 'wing': room names repeat across wings.")
                        .correction("Pass the wing the room sits in as 'wing'."));
                }
            }
            if let Some(V2RecallLensValue::String(expand)) = values.get("expand") {
                if expand != "lexicon" { return Err(V2InvalidArgument::new("$.expand", "Expansion must be 'lexicon'.")); }
                if !values.contains_key("wing_id") { return Err(V2InvalidArgument::new("$.wing_id", "Lexicon expansion requires a wing UUID.")); }
                if object.contains_key("signal") { return Err(V2InvalidArgument::new("$.expand", "Expansion cannot accompany an independent signal read.")); }
            }
            if let Some(signal) = object.get("signal") {
                if object.contains_key("preset") {
                    return Err(V2InvalidArgument::new("$.preset", "An explicit signal cannot accompany a preset."));
                }
                if !matches!(values.get("mode"), Some(V2RecallLensValue::String(mode)) if mode == "only") {
                    return Err(V2InvalidArgument::new("$.mode", "An explicit signal requires mode 'only'.")
                        .allowed(["only".to_owned()]));
                }
                if !matches!(values.get("query"), Some(V2RecallLensValue::String(query)) if !query.trim().is_empty()) {
                    return Err(V2InvalidArgument::new("$.query", "An explicit signal requires a nonempty query."));
                }
                // Each bound is named: the candidate budget and the result limit.
                for (key, bound) in [("frontier_k", "candidate budget"), ("limit", "result limit")] {
                    if matches!(values.get(key), Some(V2RecallLensValue::Integer(value)) if *value > 256) {
                        return Err(V2InvalidArgument::new(format!("$.{key}"), format!("A selected signal's {bound} must be at most 256.")));
                    }
                }
                values.insert("signal".to_owned(), V2RecallLensValue::Signal(decode_signal(signal)?));
            } else if object.contains_key("mode") {
                return Err(V2InvalidArgument::new("$.mode", "Argument 'mode' requires an explicit signal."));
            }
        }
        Ok(Self {
            operation,
            estate_id,
            values,
        })
    }
}
