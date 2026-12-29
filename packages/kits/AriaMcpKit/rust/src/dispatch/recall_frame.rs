//! `recall_frame`: a recall frame built from the `filter` argument.

use std::collections::BTreeMap;
use crate::dispatch::decode_filter_chain;
use serving_lib::{JSONRPCError, JsonValue};

/// Build a recall frame from the filter in `args`. Used by the lenses
/// that accept an optional filter.
pub fn recall_frame(
    args: &BTreeMap<String, JsonValue>,
) -> Result<locus_kit::filter::RecallFrame, JSONRPCError> {
    Ok(locus_kit::filter::RecallFrame::new(decode_filter_chain(args)?))
}
