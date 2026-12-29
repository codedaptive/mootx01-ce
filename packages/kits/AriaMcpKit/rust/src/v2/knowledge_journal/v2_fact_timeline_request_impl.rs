//! `impl V2FactTimelineRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_uuid, required_string, strict_object, V2DecodeResult};

use super::decode_canonical_query::decode_canonical_query;
use super::decode_helpers::{bounded, nonempty, optional_nonempty};
use super::V2FactTimelineRequest;

impl V2FactTimelineRequest {
    pub fn decode(v: &JsonValue) -> V2DecodeResult<Self> {
        let o = strict_object(v, ["subject", "predicate", "limit", "estate_id", "catalog_id", "shape_id",
            "predicates", "assertion_kinds", "polarities", "modalities", "source_states", "source_ids", "cursor"])?;
        let subject = nonempty(required_string(o, "subject")?, "subject")?;
        let predicate = optional_nonempty(o, "predicate")?;
        let limit = bounded(o, "limit", 200, 500)?;
        let estate_id = optional_uuid(o, "estate_id")?;
        let canonical_query = decode_canonical_query(o, Some(subject.clone()), predicate.clone(), None, None, limit)?;
        Ok(Self { canonical_query, subject, predicate, limit, estate_id })
    }
}
