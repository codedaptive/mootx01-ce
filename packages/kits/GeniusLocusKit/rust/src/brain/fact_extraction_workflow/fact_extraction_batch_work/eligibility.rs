// Whether the batch may run local work now, and whether a provider-upgrade
// ticket is still consented.

use std::sync::Arc;

use super::FactExtractionBatchWork;
use crate::brain::fact_extraction_workflow::failure;
use crate::coordinator::GeniusLocusKitError;
use crate::local_execution_eligibility::*;

impl FactExtractionBatchWork {
    pub(super) fn resource_eligibility(&self)->LocalExecutionReport {
        local_execution_admission(self.local_execution_input.as_ref().map(|source|source()),self.execution_request,self.local_mode)
    }

    pub(super) fn upgrade_still_consented(&self,ticket:&crate::preferred_worker::ProviderUpgradeTicket)->Result<bool,GeniusLocusKitError> {
        // The consent lives in the preferences table's feature preference row.
        let raw=crate::estate_preference_table::EstatePreferenceTable::new(Arc::clone(&self.qualification_storage))
            .setting(&format!("{}{}",crate::estate_preference_table::EstateSettingKeys::FEATURE_PREFERENCE_PREFIX,ticket.work_key.task_id))
            .map_err(failure)?;
        let Some(raw)=raw else {return Ok(false)};
        let preference:crate::preferred_worker::FeaturePreference=serde_json::from_str(&raw).map_err(failure)?;
        if !preference.enabled || preference.upgrade_policy.mode!=crate::preferred_worker::ProviderUpgradeMode::SelectedSources
            || !preference.upgrade_policy.work_keys.contains(&ticket.work_key) {return Ok(false)}
        let Some(source)=self.estate.get_drawer(&ticket.work_key.source_revision.source_id).map_err(failure)? else {return Ok(false)};
        // The source must still be a
        // fact-extraction source (live; active cluster or superseded).
        Ok(source.is_fact_extraction_source() && crate::derivations::FactDerivationAdapter::source_revision(&self.estate_id,&source)==ticket.work_key.source_revision)
    }
}
