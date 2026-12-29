use genius_locus_kit::estate_preference_table::FactQualityLevelSetting;

use serving_lib::JsonValue;
use crate::v2::codec::{required_string, strict_object, V2DecodeResult, V2InvalidArgument};

use super::{V2FactQualityLevelSetRequest, FACT_QUALITY_LEVEL_STATUS_TOOL};

/// The levels as the tools write them, strictest first.
fn level_values() -> Vec<String> {
    FactQualityLevelSetting::LEVELS.iter().map(|level| level.to_string()).collect()
}

impl V2FactQualityLevelSetRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["kind", "level"])?;
        let kind = required_string(object, "kind")?.to_owned();
        let level = required_string(object, "level")?.to_owned();
        if !FactQualityLevelSetting::KINDS.contains(&kind.as_str()) {
            return Err(V2InvalidArgument::new("$.kind", "kind must be a fact kind")
                .allowed(FactQualityLevelSetting::KINDS.iter().map(|kind| kind.to_string()).collect::<Vec<_>>())
                .correction(format!("Pass one of the allowed kinds; {FACT_QUALITY_LEVEL_STATUS_TOOL} lists every kind with its level.")));
        }
        if FactQualityLevelSetting::level_named(&level).is_none() {
            // `data.allowed` is sorted (the message keeps the levels strictest first).
            let mut allowed = level_values();
            allowed.sort();
            return Err(V2InvalidArgument::new("$.level", format!("level must be one of {}", level_values().join(", ")))
                .allowed(allowed)
                .correction(format!("Pass one of the allowed levels as a string; {FACT_QUALITY_LEVEL_STATUS_TOOL} shows the current levels.")));
        }
        Ok(Self { kind, level })
    }
}
