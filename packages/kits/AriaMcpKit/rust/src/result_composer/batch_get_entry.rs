//! `BatchGetEntry`, one entry of an S2 batch-get result.

use super::CandidateRowData;

/// One entry in a S2 batch-get result (found row or not-found id).
pub enum BatchGetEntry {
    Found(CandidateRowData),
    NotFound(String),
}
