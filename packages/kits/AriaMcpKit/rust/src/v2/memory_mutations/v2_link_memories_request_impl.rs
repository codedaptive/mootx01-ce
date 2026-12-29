//! Decoding of `moot_link_memories` arguments.

use serving_lib::JsonValue;
use crate::v2::codec::{
    optional_bool, optional_string, optional_uuid, required_uuid, strict_object, V2DecodeResult, V2InvalidArgument,
};

use super::required_nonempty::required_nonempty;
use super::V2LinkMemoriesRequest;

impl V2LinkMemoriesRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["from_id", "to_id", "relationship", "confidence", "evidence", "proposed", "estate_id"])?;
        let from_id = required_uuid(object, "from_id")?;
        let to_id = required_uuid(object, "to_id")?;
        if from_id == to_id { return Err(V2InvalidArgument::new("$.to_id", "from_id and to_id must differ.")); }
        let relationship = required_nonempty(object, "relationship")?;
        let confidence = optional_string(object, "confidence")?.map(str::to_owned);
        let evidence = optional_string(object, "evidence")?.map(str::to_owned);
        // An absent key means active — the default for callers that do not
        // supply the flag.
        let proposed = optional_bool(object, "proposed")?.unwrap_or(false);
        let estate_id = optional_uuid(object, "estate_id")?;
        // The relationship's value is checked last, after
        // every other argument has decoded.
        if !matches!(relationship.as_str(),
            "blocks" | "contradicts" | "covers" | "derives_from" | "elaborates"
            | "exemplifies" | "extends" | "precedes" | "references" | "refines"
            | "relates" | "responds_to" | "supersedes" | "supports" | "validates"
        ) {
            return Err(V2InvalidArgument::new("$.relationship", format!("Unsupported relationship '{}'.", crate::v2::codec::echo(&relationship)))
                .allowed(["blocks", "contradicts", "covers", "derives_from", "elaborates", "exemplifies", "extends", "precedes", "references", "refines", "relates", "responds_to", "supersedes", "supports", "validates"].map(str::to_owned))
                .correction("use one of the documented relationship values"));
        }
        Ok(Self { from_id, to_id, relationship, confidence, evidence, proposed, estate_id })
    }
}
