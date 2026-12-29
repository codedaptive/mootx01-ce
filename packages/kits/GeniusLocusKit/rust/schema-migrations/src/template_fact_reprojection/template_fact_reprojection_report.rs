// What one template-fact re-projection pass did.

/// What one re-projection pass did. Every stored fact whose canonical value
/// carries a template payload is counted exactly once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TemplateFactReprojectionReport {
    /// Canonical rows carrying a template payload.
    pub examined: usize,
    /// Facts whose triple, search projection or canonical value changed.
    pub rewritten: usize,
    /// Rewritten facts whose stored payload fields were v3 names, converted
    /// to v4 fields in the same rewrite (a subset of `rewritten`).
    pub converted: usize,
    /// Facts already carrying the installed library's projection.
    pub unchanged: usize,
    /// Facts whose template the installed library does not have; left unchanged.
    pub missing_template: usize,
    /// Facts whose stored fields project to no subject or object under the
    /// installed library; left unchanged.
    pub unprojectable: usize,
    /// Canonical rows whose `kg_facts` row is gone; left unchanged.
    pub missing_fact: usize,
    /// Facts whose derivation result is not accepted in this estate (rows a
    /// peer synced ahead of their result); left unchanged until it is.
    pub awaiting_acceptance: usize,
}
