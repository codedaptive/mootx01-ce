//! `EstateCoordinator::request_matrix_refresh`: Enqueue work and return a ticket.

use super::*;

impl EstateCoordinator {
    /// Enqueue work and return a ticket. A serving host must release its
    /// coordinator mutex before waiting. The clock is epoch milliseconds.
    pub fn request_matrix_refresh(
        &mut self, handle: &EstateHandle, now_millis: i64,
        limits: crate::matrix::MatrixRefreshLimits, training_only: bool,
    ) -> Result<(crate::matrix::MatrixRefreshDisposition, crate::matrix::MatrixRefreshTicket), VerbDispatchError> {
        self.request_matrix_refresh_for_verb("requestMatrixRefresh", handle, now_millis, limits, training_only)
    }
}
