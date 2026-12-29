use locus_kit::filter::Filter;

use super::recall_filter::recall_filter;
use super::{V2PreciseRecallFailure, V2RecallLensRequest};

/// The request's filter narrowed to its place: `wing`, and on
/// `moot_recall_shaped` the `room` inside it. Room names repeat across wings,
/// so a room is only ever applied with its wing (the decoder refuses a room
/// without one, and only the shaped grammar admits `room`); the result is one
/// flat `All` so the lanes that read a named scope (`names_wing_scope`) see
/// both predicates.
pub(crate) fn scoped_filter(request: &V2RecallLensRequest) -> Result<Filter, V2PreciseRecallFailure> {
    let filter = recall_filter(request)?;
    Ok(match (request.optional_string("wing"), request.optional_string("room")) {
        (Some(wing), Some(room)) => Filter::All(vec![
            filter,
            Filter::InWing(wing.to_owned()),
            Filter::InRoom(room.to_owned()),
        ]),
        (Some(wing), None) => Filter::All(vec![filter, Filter::InWing(wing.to_owned())]),
        (None, _) => filter,
    })
}
