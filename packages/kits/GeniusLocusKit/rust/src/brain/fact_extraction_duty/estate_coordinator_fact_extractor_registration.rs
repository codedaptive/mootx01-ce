// brain/fact_extraction_duty/estate_coordinator_fact_extractor_registration.rs —
// the coordinator's fact-qualifier activation and fact-extractor lookup and
// removal.

use std::sync::Arc;

use fact_extraction_kit::contract::FactExtractor;

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    pub fn activate_fact_qualifier(&mut self, qualifier: Arc<dyn fact_extraction_kit::FactQualifier>,
        policy: fact_extraction_kit::FactQualificationPolicy, language_hint: Option<String>,
        handle: &EstateHandle) -> Result<(), GeniusLocusKitError> {
        self.storages.get(handle).ok_or(GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid })?;
        // The qualifier's package id is every qualification envelope's `packageId` (2S21g).
        crate::derivations::require_ascii_setting(qualifier.package_id(), "packageId")?;
        // Its recipe id and the policy's profile id are the envelope's
        // `providerRecipeId` and `qualityProfileId` (2S21h, Q3 A).
        crate::derivations::require_ascii_setting(qualifier.provider_recipe_id(), "providerRecipeId")?;
        crate::derivations::require_ascii_setting(&policy.profile_id, "profileId")?;
        // Its template catalog id is every template-selection receipt's catalog
        // (`template-selection-v1:`) and part of the work key (2S21i, 2S21h Q3
        // reach A). Qualifiers without a catalog skip this check.
        if let Some(catalog) = qualifier.template_catalog_id() {
            crate::derivations::require_ascii_setting(catalog, "templateCatalogId")?;
        }
        let previous_qualifier=self.fact_qualifiers.insert(*handle, qualifier);
        let previous_policy=self.fact_qualification_policies.insert(*handle, policy);
        let previous_language=self.fact_qualification_languages.get(handle).cloned();
        if let Some(language) = language_hint { self.fact_qualification_languages.insert(*handle, language); }
        else { self.fact_qualification_languages.remove(handle); }
        if let (Some(extractor),Some(recipe)) = (self.fact_extractors.get(handle).cloned(),self.fact_extractor_recipe_ids.get(handle).cloned()) {
            if let Err(error)=self.activate_fact_extractor(extractor,&recipe,handle) {
                match previous_qualifier { Some(value)=>{self.fact_qualifiers.insert(*handle,value);},None=>{self.fact_qualifiers.remove(handle);} }
                match previous_policy { Some(value)=>{self.fact_qualification_policies.insert(*handle,value);},None=>{self.fact_qualification_policies.remove(handle);} }
                match previous_language { Some(value)=>{self.fact_qualification_languages.insert(*handle,value);},None=>{self.fact_qualification_languages.remove(handle);} }
                return Err(error);
            }
        }
        Ok(())
    }

    pub fn unregister_fact_extractor(&mut self, handle: &EstateHandle) {
        self.fact_extractors.remove(handle);
        self.fact_extractor_recipe_ids.remove(handle);
        self.fact_qualifiers.remove(handle);
        self.fact_qualification_policies.remove(handle);
        self.fact_qualification_languages.remove(handle);
    }

    pub fn registered_fact_extractor(
        &self,
        handle: &EstateHandle,
    ) -> Option<Arc<dyn FactExtractor>> {
        self.fact_extractors.get(handle).cloned()
    }
}
