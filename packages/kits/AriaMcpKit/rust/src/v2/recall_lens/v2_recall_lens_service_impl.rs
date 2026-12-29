//! Running one request through a recall-lens service: admit, lower, then revalidate.
use super::{
    V2RecallLensAuthority, V2RecallLensError, V2RecallLensLower, V2RecallLensRequest, V2RecallLensResult,
    V2RecallLensService,
};

impl<A: V2RecallLensAuthority, L: V2RecallLensLower> V2RecallLensService<A, L> {
    pub fn execute(
        &self,
        request: V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        let operation = request.operation;
        let admission = self
            .authority
            .admit(operation, request.estate_id)
            .map_err(|_| V2RecallLensError::Unavailable)?;
        let result = self
            .lower
            .execute(&admission, &request)
            .map_err(|_| V2RecallLensError::Unavailable)?;
        if result.operation != operation {
            return Err(V2RecallLensError::Unavailable);
        }
        self.authority
            .revalidate(&admission)
            .map_err(|_| V2RecallLensError::OutcomeUnverified(operation))?;
        Ok(result)
    }
}
