use serving_lib::JsonValue;
use crate::v2::codec::{optional_bool, optional_integer, optional_string, optional_uuid, required_string, strict_object, V2DecodeResult, V2InvalidArgument};

use super::nonempty::nonempty;
use super::request_limits::{DEFAULT_SEARCH_LIMIT, MAX_SEARCH_LIMIT};
use super::v2_answer_mode::V2AnswerMode;
use super::v2_memory_search_request::V2MemorySearchRequest;
use super::v2_search_door::V2SearchDoor;
use super::v2_search_filter::V2SearchFilter;
use super::v2_search_media_type::V2SearchMediaType;
use super::v2_search_ordering::V2SearchOrdering;
use super::v2_search_scoring::V2SearchScoring;
use super::v2_search_target::V2SearchTarget;

impl V2MemorySearchRequest {
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let object = strict_object(value, ["query", "near", "limit", "filter", "wing", "media_type", "explain", "door", "scoring", "ordering", "frontier_k", "formula", "formula_params", "answer", "estate_id"])?;
        // Exactly one of query / near: decided by which
        // keys are present, before either value is read.
        let target = match crate::v2::codec::require_exactly_one(object, &["query", "near"])? {
            "query" => V2SearchTarget::Query(nonempty(required_string(object, "query")?, "query")?.to_owned()),
            _ => V2SearchTarget::Near(crate::v2::codec::required_uuid(object, "near")?),
        };
        let limit = optional_integer(object, "limit")?.unwrap_or(DEFAULT_SEARCH_LIMIT as i64);
        if !(1..=MAX_SEARCH_LIMIT as i64).contains(&limit) {
            return Err(V2InvalidArgument::new("$.limit", format!("Argument 'limit' must be between 1 and {MAX_SEARCH_LIMIT}.")));
        }
        // Decode order after the limit: answer, formula, formula_params, then
        // filter, wing, media_type, door, scoring, ordering.
        let answer = match optional_string(object, "answer")? {
            None          => None,
            Some("never")  => Some(V2AnswerMode::Never),
            Some("always") => Some(V2AnswerMode::Always),
            Some("auto")   => Some(V2AnswerMode::Auto),
            Some(unknown) => return Err(V2InvalidArgument::new("$.answer",
                format!("Unknown answer: {}. Valid: never, always, auto", crate::v2::codec::echo(unknown)))),
        };
        // formula / formula_params: the Shape names the calculation. The
        // name must be a formula the Ranker library carries; the parameters
        // an object of numbers (anything else fails closed).
        let formula = match optional_string(object, "formula")? {
            None => None,
            Some(name) => {
                if genius_locus_kit::recall_ranker::RecallFormula::parse(name).is_none() {
                    let valid = genius_locus_kit::recall_ranker::RecallFormula::ALL.iter()
                        .map(|f| f.as_str()).collect::<Vec<_>>().join(", ");
                    return Err(V2InvalidArgument::new("$.formula", format!("Unknown formula: {}. Valid: {valid}", crate::v2::codec::echo(name))));
                }
                Some(name.to_owned())
            }
        };
        let mut formula_params = std::collections::HashMap::new();
        if let Some(raw) = object.get("formula_params") {
            let map = raw.as_object().ok_or_else(|| V2InvalidArgument::new(
                "$.formula_params", "Argument 'formula_params' must be an object of numbers.".to_owned()))?;
            for (key, value) in map {
                let number = value.as_f64().ok_or_else(|| V2InvalidArgument::new(
                    "$.formula_params", format!("Argument 'formula_params.{}' must be a number.", crate::v2::codec::echo(key))))?;
                formula_params.insert(key.clone(), number as f32);
            }
        }
        // Five validated fields: unknown values produce -32602 INVALID_PARAMS.
        // The message text is identical across ports.
        let filter = match optional_string(object, "filter")? {
            None                  => None,
            Some("unconfirmed")   => Some(V2SearchFilter::Unconfirmed),
            Some("userConfirmed") => Some(V2SearchFilter::UserConfirmed),
            Some("exportable")    => Some(V2SearchFilter::Exportable),
            Some("contained")     => Some(V2SearchFilter::Contained),
            Some("pinned")        => Some(V2SearchFilter::Pinned),
            Some(unknown) => return Err(V2InvalidArgument::new("$.filter",
                format!("Unknown filter: {}. Valid: unconfirmed, userConfirmed, exportable, contained, pinned", crate::v2::codec::echo(unknown)))),
        };
        let wing = optional_string(object, "wing")?.map(str::to_owned);
        let media_type = match optional_string(object, "media_type")? {
            None          => None,
            Some("voice") => Some(V2SearchMediaType::Voice),
            Some("image") => Some(V2SearchMediaType::Image),
            Some(unknown) => return Err(V2InvalidArgument::new("$.media_type",
                format!("Unknown media_type: {}. Valid: voice, image", crate::v2::codec::echo(unknown)))),
        };
        // "guess" is valid at decode; the service resolves it against the provisioned
        // DoorManifest because that requires the estate handle.
        let door = match optional_string(object, "door")? {
            None                   => None,
            Some("guess")          => Some(V2SearchDoor::Guess),
            Some("raw")            => Some(V2SearchDoor::Raw),
            Some("rrf")            => Some(V2SearchDoor::Rrf),
            Some("matrixAware")    => Some(V2SearchDoor::MatrixAware),
            Some("discriminative") => Some(V2SearchDoor::Discriminative),
            Some(unknown) => return Err(V2InvalidArgument::new("$.door",
                format!("Unknown door: {}. Valid: guess, raw, rrf, matrixAware, discriminative", crate::v2::codec::echo(unknown)))),
        };
        let scoring = match optional_string(object, "scoring")? {
            None                   => None,
            Some("raw")            => Some(V2SearchScoring::Raw),
            Some("rrf")            => Some(V2SearchScoring::Rrf),
            Some("matrixAware")    => Some(V2SearchScoring::MatrixAware),
            Some("discriminative") => Some(V2SearchScoring::Discriminative),
            Some(unknown) => return Err(V2InvalidArgument::new("$.scoring",
                format!("Unknown scoring: {}. Valid: raw, rrf, matrixAware, discriminative", crate::v2::codec::echo(unknown)))),
        };
        // "byRelevanceDesc" is a compatibility spelling that decodes to its own
        // variant; the service maps it to ByEventTimeDesc as a tie-break.
        let ordering = match optional_string(object, "ordering")? {
            None                      => None,
            Some("byEventTimeDesc") => Some(V2SearchOrdering::ByEventTimeDesc),
            Some("byEventTimeAsc")  => Some(V2SearchOrdering::ByEventTimeAsc),
            Some("byRoomAsc")         => Some(V2SearchOrdering::ByRoomAsc),
            Some("byRelevanceDesc")   => Some(V2SearchOrdering::ByRelevanceDesc),
            Some(unknown) => return Err(V2InvalidArgument::new("$.ordering",
                format!("Unknown ordering: {}. Valid: byEventTimeDesc, byEventTimeAsc, byRoomAsc, byRelevanceDesc", crate::v2::codec::echo(unknown)))),
        };
        // Decode order at the end: frontier_k, explain, estate.
        let frontier_k = optional_integer(object, "frontier_k")?;
        let explain = optional_bool(object, "explain")?;
        let estate_id = optional_uuid(object, "estate_id")?;
        Ok(Self {
            estate_id, target, limit: limit as usize,
            filter, wing,
            media_type, explain,
            door, scoring, ordering,
            frontier_k,
            formula, formula_params,
            answer,
        })
    }
}
