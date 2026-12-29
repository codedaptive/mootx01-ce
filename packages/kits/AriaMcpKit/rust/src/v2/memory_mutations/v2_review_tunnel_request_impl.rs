//! Decoding of `moot_review_tunnel` arguments.

use serving_lib::JsonValue;
use crate::v2::codec::{
    optional_string, optional_uuid, required_string, required_uuid, strict_object, V2DecodeResult, V2InvalidArgument,
};

use super::{V2ReviewTunnelRequest, V2TunnelDecision};

impl V2ReviewTunnelRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["tunnel_id", "decision", "note", "estate_id"])?;
        // Decode order: the tunnel, then the decision.
        let tunnel_id = required_uuid(object, "tunnel_id")?;
        let decision = match required_string(object, "decision")? {
            "accept" => V2TunnelDecision::Accept,
            "endorse" => V2TunnelDecision::Endorse,
            "reject" => V2TunnelDecision::Reject,
            other => return Err(V2InvalidArgument::new("$.decision", format!("Unsupported review decision '{}'.", crate::v2::codec::echo(other)))
                .allowed(["accept", "endorse", "reject"].map(str::to_owned))),
        };
        Ok(Self { tunnel_id, decision, note: optional_string(object, "note")?.map(str::to_owned), estate_id: optional_uuid(object, "estate_id")? })
    }
}
