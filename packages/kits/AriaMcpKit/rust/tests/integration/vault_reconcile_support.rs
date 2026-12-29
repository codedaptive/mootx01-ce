use aria_mcp::v2::data_mobility::{V2DataMobilityAdmission, V2DataMobilityAuthority, V2DataMobilityOperation};
use genius_locus_kit::EstateHandle;
use uuid::Uuid;

pub(super) struct Authority { pub(super) estate_id: Uuid, pub(super) estate_handle: EstateHandle }
impl V2DataMobilityAuthority for Authority {
    fn admit(&self, _: V2DataMobilityOperation, _: Option<Uuid>) -> Result<V2DataMobilityAdmission, String> {
        Ok(V2DataMobilityAdmission {
            estate_id: self.estate_id,
            estate_handle: self.estate_handle,
            caller_binding: "test".to_owned(),
            authorization_generation: "test".to_owned(),
            now_millis: 1_700_000_456_000,
        })
    }
    fn revalidate(&self, _: &V2DataMobilityAdmission) -> Result<(), ()> { Ok(()) }
}
