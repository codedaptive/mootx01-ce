//! `EstateCoordinator::kg_facts`.

use super::*;

impl EstateCoordinator {
    /// Active KG facts filtered by exact subject and/or source drawer id,
    /// oldest `filed_at` first; both `None` reads every active fact. Applies no
    /// sensitivity ceiling, so callers gate the result themselves.
    ///
    /// A handle not in the registry is `EstateNotOpen`; a quiesced or draining
    /// estate is `EstateQuiesced`.
    pub fn kg_facts(
        &self,
        handle: &EstateHandle,
        subject_eq: Option<&str>,
        source_drawer_id_eq: Option<&str>,
    ) -> Result<Vec<locus_kit::kg_fact::KGFact>, VerbDispatchError> {
        if !self.registry.contains_key(handle) {
            return Err(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid });
        }
        let estate = self.estate_for_verb(handle)?;
        let mut facts = match source_drawer_id_eq {
            Some(source) => estate.kg_facts_for_drawer(source),
            None => estate.all_kg_facts(),
        }
        .map_err(|e| remap("kgFacts", &uuid_to_str(&handle.estate_uuid), e))?;
        if let Some(subject) = subject_eq {
            facts.retain(|fact| fact.subject == subject);
        }
        Ok(facts)
    }
}
