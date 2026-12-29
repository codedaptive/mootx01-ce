use uuid::Uuid;

use super::{V2DreamAdmission, V2DreamAuthorityError};

pub trait V2DreamAuthority: Send + Sync {
    fn admit(
        &self,
        requested_estate_id: Option<Uuid>,
        requested_now: Option<i64>,
    ) -> Result<V2DreamAdmission, V2DreamAuthorityError>;
    fn revalidate(&self, admission: &V2DreamAdmission) -> Result<(), ()>;
}
