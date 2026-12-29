//! The lower adapter that runs an admitted recall-lens request.
use super::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};

pub trait V2RecallLensLower: Send + Sync {
    fn execute(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError>;
}
