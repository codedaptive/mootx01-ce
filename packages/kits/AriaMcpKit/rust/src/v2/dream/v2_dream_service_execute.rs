use super::{V2DreamAuthority, V2DreamAuthorityError, V2DreamError, V2DreamLower, V2DreamRequest, V2DreamResult, V2DreamService};

impl<A: V2DreamAuthority, L: V2DreamLower> V2DreamService<A, L> {
    pub fn execute(&self, request: V2DreamRequest) -> Result<V2DreamResult, V2DreamError> {
        let admission = self.authority
            .admit(request.estate_id, request.now_millis)
            .map_err(|e| match e {
                V2DreamAuthorityError::Unavailable => V2DreamError::Unavailable,
                V2DreamAuthorityError::InvalidArgument(msg) => V2DreamError::InvalidArgument(msg),
            })?;
        let outcome = self.lower.run(&admission, &request).map_err(|_| V2DreamError::Unavailable)?;
        self.authority.revalidate(&admission).map_err(|_| V2DreamError::OutcomeUnverified)?;
        Ok(V2DreamResult { status: outcome.status(), cycle: outcome.receipt().cloned() })
    }
}
