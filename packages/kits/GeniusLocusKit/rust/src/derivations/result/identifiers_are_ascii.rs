// identifiers_are_ascii.rs: whether a work key can become an envelope's identifiers.

impl crate::derivations::WorkKey {
    /// Whether every work-key and source-revision field is ASCII, as
    /// `DerivationResult::new` requires of an envelope. A worker checks it before
    /// it runs a model, so one source whose identity cannot be an envelope is
    /// deferred on its own.
    pub(crate) fn identifiers_are_ascii(&self) -> bool {
        let revision = &self.source_revision;
        [&self.task_id, &self.semantic_recipe_id, &self.catalog_id, &self.target_policy_revision, &revision.estate_id,
            &revision.source_id, &revision.content_digest, &revision.context_revision].iter().all(|field| field.is_ascii())
    }
}
