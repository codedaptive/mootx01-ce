//! `impl V2ReviewFactRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, optional_uuid, required_uuid, strict_object, V2DecodeResult, V2InvalidArgument};

use super::decode_helpers::optional_nonempty;
use super::{V2ReviewDecision, V2ReviewFactRequest};

impl V2ReviewFactRequest {
    pub fn decode(v: &JsonValue) -> V2DecodeResult<Self> {
        let o = strict_object(v, ["fact_id", "decision", "note", "estate_id"])?;
        let fact_id = required_uuid(o, "fact_id")?;
        let decision = match optional_string(o, "decision")? {
            Some("accept") => V2ReviewDecision::Accept,
            Some("decline") => V2ReviewDecision::Decline,
            _ => return Err(V2InvalidArgument::new("$.decision", "Expected 'accept' or 'decline'.")),
        };
        Ok(Self { fact_id, decision, note: optional_nonempty(o, "note")?, estate_id: optional_uuid(o, "estate_id")? })
    }
}
