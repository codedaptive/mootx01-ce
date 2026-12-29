//! Entry for a claims object into an open shadow mutation session.

use super::shadow_session::{session_for_rows, ShadowOperation};
use super::ShadowAdmission;
use crate::error::SynapseKitError;
use persistence_kit::RowStore;
use std::sync::Arc;

/// Validate claims ownership before exposing the underlying transaction rows.
pub(crate) fn claim_session(
    admission: &Arc<ShadowAdmission>, rows: &Arc<dyn RowStore>,
) -> Result<(Arc<dyn RowStore>, ShadowOperation), SynapseKitError> {
    let session = session_for_rows(rows).ok_or_else(||
        SynapseKitError::InvalidPayload("rows are not a shadow mutation session".into()))?;
    let operation = session.participant()?;
    if !Arc::ptr_eq(admission, &session.admission) {
        return Err(session.invalid("shadow mutation session belongs to another storage"));
    }
    Ok((Arc::clone(&session.rows), operation))
}
