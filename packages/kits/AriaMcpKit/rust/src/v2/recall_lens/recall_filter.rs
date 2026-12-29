//! The request's named filter with the call's date window, before any place narrowing.
use locus_kit::filter::Filter;

use super::precise_filter::precise_filter;
use super::{V2PreciseRecallFailure, V2RecallLensRequest};

pub(super) fn recall_filter(request: &V2RecallLensRequest) -> Result<Filter, V2PreciseRecallFailure> {
    precise_filter(request.optional_string("filter"))
}
