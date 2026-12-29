//! `From<VerbDispatchError>` for `DistilledRecallError`: a GLK recall failure becomes the `Recall` case.

use genius_locus_kit::coordinator::VerbDispatchError;

use super::DistilledRecallError;

impl From<VerbDispatchError> for DistilledRecallError {
    fn from(e: VerbDispatchError) -> Self {
        DistilledRecallError::Recall(e)
    }
}
