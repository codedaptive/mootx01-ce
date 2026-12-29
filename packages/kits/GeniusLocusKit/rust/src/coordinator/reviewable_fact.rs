//! `EstateCoordinator::reviewable_fact`: The estate, once `id` names a provisional fact within the
//! sensitivity ceiling.

use super::*;

impl EstateCoordinator {
    /// The estate, once `id` names a provisional fact within the sensitivity
    /// ceiling. A read error propagates (fail-closed); an absent fact, or one
    /// above the ceiling, is the absent-fact error.
    pub(super) fn reviewable_fact(&self, handle: &EstateHandle, id: &str, verb: &str) -> Result<&Estate, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        let fact = estate
            .get_kg_fact(id)
            .map_err(|e| VerbDispatchError::from(remap(verb, "", e)))?
            .filter(|f| {
                f.adjective_sensitivity().raw_value() <= locus_kit::adjectives::AdjectiveSensitivity::Elevated.raw_value()
            });
        let Some(fact) = fact else {
            return Err(VerbDispatchError::from(remap(verb, "", LocusKitError::InvalidContent(format!("kgFact not found: {id}")))));
        };
        if !fact.is_provisional() {
            return Err(VerbDispatchError::FactNotProvisional { fact_id: id.to_owned() });
        }
        Ok(estate)
    }
}
