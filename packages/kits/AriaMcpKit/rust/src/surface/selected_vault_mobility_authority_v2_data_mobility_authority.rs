//! `SelectedVaultMobilityAuthority`'s `V2DataMobilityAuthority` impl: admits the default estate only.

use super::*;

impl crate::v2::data_mobility::V2DataMobilityAuthority for SelectedVaultMobilityAuthority<'_> {
    fn admit(
        &self,
        _operation: crate::v2::data_mobility::V2DataMobilityOperation,
        requested_estate_id: Option<Uuid>,
    ) -> Result<crate::v2::data_mobility::V2DataMobilityAdmission, String> {
        let estate = &self.registry.default;
        if let Some(id) = requested_estate_id.filter(|estate_id| *estate_id != estate.estate_id) {
            return Err(format!("requested estate {id} is not the selected estate"));
        }
        Ok(crate::v2::data_mobility::V2DataMobilityAdmission {
            estate_id: estate.estate_id,
            estate_handle: estate.handle.clone(),
            caller_binding: self.registry.server_identity.clone(),
            authorization_generation: format!(
                "selected-v2-public:{}:{}",
                estate.estate_id.hyphenated(), self.registry.server_identity,
            ),
            now_millis: self.now_millis,
        })
    }

    fn revalidate(
        &self,
        admission: &crate::v2::data_mobility::V2DataMobilityAdmission,
    ) -> Result<(), ()> {
        let estate = &self.registry.default;
        (admission.estate_id == estate.estate_id
            && admission.caller_binding == self.registry.server_identity)
            .then_some(())
            .ok_or(())
    }
}
