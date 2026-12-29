// brain/fact_qualification_derivation/checkpoint_exclusions_current.rs —
// whether a typed checkpoint's exclusions and selections are still accepted.

use crate::derivations::{DerivationOutcome, DerivationStore, WorkKey};

use super::FactQualificationDerivation;

impl FactQualificationDerivation {
    pub fn checkpoint_exclusions_current(base:&WorkKey,typed:&crate::derivations::TypedFactProgress,
        store:&DerivationStore)->Result<bool,String> {
        for (digest,shapes) in &typed.qualified_excluded_shapes {
            let Some(ranges)=typed.qualified_exclusion_ranges.get(digest) else {return Ok(false)};
            let [scope]=ranges.as_slice() else {return Ok(false)};
            let work=Self::scoped_work_key(base.clone(),shapes,scope);
            if work.digest().map_err(|e|e.to_string())? != *digest {return Ok(false)}
            let Some(receipt)=store.accepted(&work).map_err(|e|e.to_string())? else {return Ok(false)};
            if receipt.outcome!=DerivationOutcome::FilteredNegative {return Ok(false)}
        }
        for (digest,coverage) in &typed.template_selections {
            let Some(revision)=coverage.template_selection_policy_revision(&base.target_policy_revision) else {return Ok(false)};
            let mut work=base.clone();work.target_policy_revision=revision;
            if work.digest().map_err(|e|e.to_string())? != *digest {return Ok(false)}
            let Some(receipt)=store.accepted(&work).map_err(|e|e.to_string())? else {return Ok(false)};
            if receipt.outcome!=DerivationOutcome::CompleteEmpty || receipt.coverage!=*coverage {return Ok(false)}
        }
        Ok(true)
    }
}
