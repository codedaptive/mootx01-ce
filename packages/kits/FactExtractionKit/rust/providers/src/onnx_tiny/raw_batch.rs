use serde::Deserialize;

use super::raw_fact::RawFact;

#[derive(Debug, Deserialize)]
pub(super) struct RawBatch {
    pub(super) facts: Option<Vec<RawFact>>,
    pub(super) fact: Option<RawFact>,
}
