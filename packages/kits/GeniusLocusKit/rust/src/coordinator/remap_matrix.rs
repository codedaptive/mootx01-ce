use super::*;
use crate::matrix::MatrixRecordError;

pub(crate) fn remap_matrix(verb: &str, estate_id: &str, error: MatrixRecordError) -> VerbError {
    let refused = match error {
        MatrixRecordError::Storage(storage) => {
            return remap(verb, estate_id, LocusKitError::Storage(storage));
        }
        refused => refused,
    };
    if !estate_id.is_empty() {
        glk_emit!(metric_names::VERB_ERROR, 1.0, {
            let mut tags = HashMap::new();
            tags.insert("estate_id".to_string(), estate_id.to_string());
            tags.insert("verb".to_string(), verb.to_string());
            tags
        });
    }
    VerbError::UnderlyingEstateFailure {
        verb: verb.to_string(),
        reason: refused.to_string(),
    }
}
