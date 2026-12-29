//! `V2DataMobilityAuthority`: admits and revalidates one operation.

use uuid::Uuid;

use super::{V2DataMobilityAdmission, V2DataMobilityOperation};

pub trait V2DataMobilityAuthority: Send + Sync {
    /// Admit one operation, or refuse it with the cause, which goes to stderr
    /// and never on the wire.
    fn admit(
        &self,
        operation: V2DataMobilityOperation,
        requested_estate_id: Option<Uuid>,
    ) -> Result<V2DataMobilityAdmission, String>;

    /// Revalidate after direct lower work and before an outcome is released.
    fn revalidate(&self, admission: &V2DataMobilityAdmission) -> Result<(), ()>;
}
