//! A recipe call's required `query` argument.
use super::request_string::request_string;
use super::{V2PreciseRecallFailure, V2RecallLensRequest};

pub(super) fn recipe_query<'a>(request: &'a V2RecallLensRequest) -> Result<&'a str, V2PreciseRecallFailure> {
    request_string(request, "query")
}
