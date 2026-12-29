//! The selected-estate authority a recall-lens service admits and revalidates through.
use uuid::Uuid;

use super::{V2RecallLensAdmission, V2RecallLensOperation};

pub trait V2RecallLensAuthority: Send + Sync {
    fn admit(
        &self,
        operation: V2RecallLensOperation,
        requested_estate_id: Option<Uuid>,
    ) -> Result<V2RecallLensAdmission, ()>;
    fn revalidate(&self, admission: &V2RecallLensAdmission) -> Result<(), ()>;
}
