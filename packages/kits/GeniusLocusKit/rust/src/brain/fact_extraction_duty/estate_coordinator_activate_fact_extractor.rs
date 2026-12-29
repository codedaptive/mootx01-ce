// brain/fact_extraction_duty/estate_coordinator_activate_fact_extractor.rs —
// the coordinator's single fact-extractor activation point and its registry
// helpers.

use std::sync::Arc;

use fact_extraction_kit::contract::{FactExtractor, FactExtractorKind, FactExtractorModelSpec};
use locus_kit::fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore};

use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;

impl EstateCoordinator {
    /// Single activation point. Attaching an unchanged active recipe creates no
    /// debt; switching recipes atomically clears bit 28 estate-wide.
    pub fn activate_fact_extractor(
        &mut self,
        extractor: Arc<dyn FactExtractor>,
        recipe_id: &str,
        handle: &EstateHandle,
    ) -> Result<usize, GeniusLocusKitError> {
        if recipe_id.is_empty() {
            return Err(GeniusLocusKitError::UnderlyingEstateFailure {
                reason: "fact extractor recipe_id must not be empty".into(),
            });
        }
        self.estate_for(handle)?;
        let storage =
            self.storages
                .get(handle)
                .cloned()
                .ok_or(GeniusLocusKitError::EstateNotOpen {
                    estate_uuid: handle.estate_uuid,
                })?;
        // `model_id@model_version` is every fact envelope's `packageId` (2S21g).
        crate::derivations::require_ascii_setting(
            &format!("{}@{}", extractor.spec().model_id, extractor.spec().model_version), "packageId")?;
        // The recipe id roots every fact envelope's `providerRecipeId`, and
        // `provider_id:model_id:model_version` is its `qualityProfileId`
        // (`FactDerivationAdapter::quality_profile_id`): refused here, naming
        // the setting, rather than at every envelope build (2S21h, Q3 A).
        crate::derivations::require_ascii_setting(recipe_id, "recipeId")?;
        crate::derivations::require_ascii_setting(&extractor.spec().provider_id, "providerId")?;
        let registry = FactExtractorModelStore::new(storage);
        // ADR-037: a template library must keep every bit this estate has
        // recorded. Checked before any registry write so a refusal leaves the
        // registry, bit 28 and the registered extractor untouched.
        if let Some(library) = extractor.template_library() {
            library.validate_recorded_bits(&registry.recorded_template_bits().map_err(glk_error)?)
                .map_err(GeniusLocusKitError::TemplateLibraryRefused)?;
        }
        let identity = crate::brain::fact_extraction_workflow::RecipeIdentity {
            execution: extractor.execution_identity(),
            capabilities: extractor.as_shaped().map(|s| s.shape_capabilities()),
            qualifier: self.fact_qualifiers.get(handle).map(|q| q.as_ref()),
            policy: self.fact_qualification_policies.get(handle),
            language_hint: self.fact_qualification_languages.get(handle).map(String::as_str),
        };
        let recipe_id = crate::brain::fact_extraction_workflow::workflow_recipe(recipe_id, extractor.spec(), &identity);
        let recipe_id = recipe_id.as_str();
        let desired = model_row(recipe_id, extractor.spec());
        if registry
            .active()
            .map_err(glk_error)?
            .as_ref()
            .is_some_and(|active| same_recipe(active, &desired))
        {
            record_template_bits(extractor.as_ref(), recipe_id, &registry)?;
            self.fact_extractors.insert(*handle, extractor);
            self.fact_extractor_recipe_ids
                .insert(*handle, recipe_id.into());
            return Ok(0);
        }
        let preference=self.feature_preference(handle,"fact-extraction").map_err(|reason| GeniusLocusKitError::UnderlyingEstateFailure {reason})?;
        registry.upsert_preserving_completed(&desired, preference.upgrade_policy.mode==crate::preferred_worker::ProviderUpgradeMode::SelectedSources).map_err(glk_error)?;
        let cleared = registry.activate_preserving_completed(recipe_id,
            preference.upgrade_policy.mode==crate::preferred_worker::ProviderUpgradeMode::SelectedSources).map_err(glk_error)?;
        // Clearing bit 28 is a bitmap write the audit log does not carry, so
        // the duty census would keep answering the debt it counted before the
        // switch and the duty would never queue the re-extraction: the next
        // count is taken fresh, as after a batch.
        self.duty_batch_ran(handle, crate::brain::duty_queue::DutyKind::FactExtraction);
        record_template_bits(extractor.as_ref(), recipe_id, &registry)?;
        self.fact_extractors.insert(*handle, extractor);
        self.fact_extractor_recipe_ids
            .insert(*handle, recipe_id.into());
        Ok(cleared)
    }
}

/// Records the extractor's template-to-bit table on its recipe row so the next
/// library is checked against it (ADR-037). No-op without a library.
fn record_template_bits(extractor: &dyn FactExtractor, recipe_id: &str, registry: &FactExtractorModelStore)
    -> Result<(), GeniusLocusKitError> {
    let Some(library) = extractor.template_library() else { return Ok(()) };
    registry.record_template_bits(recipe_id, &library.template_bits()).map_err(glk_error)
}

fn model_row(recipe_id: &str, spec: &FactExtractorModelSpec) -> FactExtractorModelRow {
    FactExtractorModelRow::new(
        recipe_id.into(),
        spec.provider_id.clone(),
        spec.model_id.clone(),
        spec.model_version.clone(),
        spec.schema_version.clone(),
        match spec.extractor_kind {
            FactExtractorKind::FoundationModel => "foundationModel",
            FactExtractorKind::SpecializedModel => "specializedModel",
        }
        .into(),
        spec.maximum_input_characters as i64,
        spec.maximum_facts_per_source as i64,
        false,
    )
}

fn same_recipe(lhs: &FactExtractorModelRow, rhs: &FactExtractorModelRow) -> bool {
    lhs.is_active()
        && lhs.recipe_id == rhs.recipe_id
        && lhs.provider_id == rhs.provider_id
        && lhs.model_id == rhs.model_id
        && lhs.model_version == rhs.model_version
        && lhs.schema_version == rhs.schema_version
        && lhs.extractor_kind == rhs.extractor_kind
        && lhs.maximum_input_characters == rhs.maximum_input_characters
        && lhs.maximum_facts_per_source == rhs.maximum_facts_per_source
}

fn glk_error(error: locus_kit::error::LocusKitError) -> GeniusLocusKitError {
    GeniusLocusKitError::UnderlyingEstateFailure {
        reason: error.to_string(),
    }
}
