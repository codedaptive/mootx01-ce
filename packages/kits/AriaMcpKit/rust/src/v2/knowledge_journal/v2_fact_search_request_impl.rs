//! `impl V2FactSearchRequest`: decode.

use locus_kit::fact_query::KGFactReviewState;

use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, optional_uuid, strict_object, V2DecodeResult, V2InvalidArgument};

use super::decode_canonical_query::decode_canonical_query;
use super::decode_helpers::{bounded, optional_nonempty};
use super::V2FactSearchRequest;

impl V2FactSearchRequest {
    pub fn decode(v: &JsonValue) -> V2DecodeResult<Self> {
        let o = strict_object(v, ["query", "subject", "predicate", "object", "limit", "estate_id", "filter",
            "catalog_id", "shape_id", "predicates", "assertion_kinds", "polarities", "modalities",
            "source_states", "source_ids", "cursor"])?;
        // Decode order: the four texts, the limit, the estate, the canonical
        // query, then the review filter.
        let query = optional_nonempty(o, "query")?;
        let subject = optional_nonempty(o, "subject")?;
        let predicate = optional_nonempty(o, "predicate")?;
        let object = optional_nonempty(o, "object")?;
        let limit = bounded(o, "limit", 100, 500)?;
        let estate_id = optional_uuid(o, "estate_id")?;
        let mut canonical_query = decode_canonical_query(o, subject.clone(), predicate.clone(), query.clone(), object.clone(), limit)?;
        let review_state = match optional_string(o, "filter")? {
            None => None,
            Some(name) => Some(KGFactReviewState::from_name(name)
                .ok_or_else(|| V2InvalidArgument::new("$.filter", "Expected 'provisional' or 'accepted'."))?),
        };
        if let Some(query) = canonical_query.as_mut() { query.review_state = review_state; }
        Ok(Self { canonical_query, query, subject, predicate, object, limit, estate_id, review_state, source_id_exact: None, subject_exact: None })
    }
}
