use std::sync::Arc;

use super::{live_jev_key, FactChainPreferences};

/// The Jev judge's setup over the product transport when the estate turned it
/// on and holds a key in the `preferences` snapshot, else `None`; a switch row
/// that names nothing leaves Jev off and is reported. The judge reads the key in
/// force in `table` before each request (`live_jev_key`), so turning the switch
/// off or clearing the key stops requests at once; with no table (it could not
/// be had) there is no Jev judge at all, so a key that could not be revoked is
/// never handed out. Each kind of request failure
/// is reported once per extractor (the fact then goes to the local judge). No
/// line carries the key.
pub fn jev_judge_setup(
    preferences: &FactChainPreferences,
    table: Option<genius_locus_kit::estate_preference_table::EstatePreferenceTable>,
) -> Option<fact_extraction_kit_providers::JevJudgeSetup> {
    // The snapshot decides whether to wrap; the key itself is read live.
    match preferences.jev_key() {
        Ok(Some(_)) => {}
        Ok(None) => return None,
        Err(reason) => {
            eprintln!("AriaResident: {reason}; the Jev judge stays off");
            return None;
        }
    }
    let Some(table) = table else {
        eprintln!("AriaResident: the estate preferences cannot be read live; the Jev judge stays off");
        return None;
    };
    let seen = std::sync::Mutex::new(std::collections::BTreeSet::new());
    Some(fact_extraction_kit_providers::JevJudgeSetup {
        key_source: live_jev_key(table),
        clock: fact_extraction_kit_providers::jev_wall_clock(),
        transport: Arc::new(fact_extraction_kit_providers::NativeTlsJevTransport),
        failure_log: Some(Arc::new(move |failure: &fact_extraction_kit_providers::jev_fact_judge::JevJudgeFailure| {
            if seen.lock().map(|mut seen| seen.insert(failure.to_string())).unwrap_or(false) {
                eprintln!("AriaResident: {failure}; the local judge decides");
            }
        })),
    })
}
