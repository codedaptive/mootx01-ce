//! The strict argument decoder of `V2ConfirmMigrationRequest`.
use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, strict_object, V2DecodeResult, V2InvalidArgument};

use super::V2ConfirmMigrationRequest;

impl V2ConfirmMigrationRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["winner_branch_id", "discard_branch_ids", "estate_id"])?;
        // Validation order: the winner, then the discards, then the
        // discard-only presence rule.
        let winner_branch_id = optional_uuid(object, "winner_branch_id")?;
        let discard_branch_ids = match object.get("discard_branch_ids") {
            None => Vec::new(),
            Some(JsonValue::Array(values)) => values.iter().enumerate().map(|(index, value)| {
                value.as_str().and_then(|raw| crate::v2::codec::decode_uuid(raw, "$").ok()).ok_or_else(|| {
                    V2InvalidArgument::new(format!("$.discard_branch_ids[{index}]"), "Each discard branch id must be a UUID.")
                })
            }).collect::<V2DecodeResult<Vec<_>>>()?,
            Some(_) => return Err(V2InvalidArgument::new("$.discard_branch_ids", "Argument 'discard_branch_ids' must be an array of UUIDs.")),
        };
        // Without a winner the call is a discard-only release, and it must name
        // at least one candidate. A call with neither is refused here so it
        // cannot reach the lower kit as a silent no-op.
        if winner_branch_id.is_none() && discard_branch_ids.is_empty() {
            return Err(V2InvalidArgument::new(
                "$.discard_branch_ids",
                "Argument 'discard_branch_ids' must be a non-empty array of UUIDs when 'winner_branch_id' is omitted.",
            ));
        }
        Ok(Self {
            winner_branch_id,
            discard_branch_ids,
            estate_id: optional_uuid(object, "estate_id")?,
        })
    }
}
