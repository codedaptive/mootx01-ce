// reduction_signals/reduction_query_impl.rs
//
// Inherent impl of `ReductionQuery`.

use super::ReductionQuery;

impl ReductionQuery {
    /// Build a query context; `udc_code` defaults to unanchored.
    pub fn new(text: impl Into<String>) -> Self {
        ReductionQuery {
            text: text.into(),
            udc_code: String::new(),
            qid: String::new(),
        }
    }
}
