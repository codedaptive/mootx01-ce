use crate::row_state::{RowState, RowVerb};
use super::TransitionKey;

impl TransitionKey {
    pub const fn new(from: RowState, verb: RowVerb) -> Self {
        Self { from, verb }
    }
}
