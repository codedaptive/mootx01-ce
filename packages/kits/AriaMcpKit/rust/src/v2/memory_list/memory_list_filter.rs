//! `MemoryListFilter`: the optional selector of a memory listing.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryListFilter {
    MissingSubject,
    /// Drawers whose exportability (adjective bits 12-17) is Public. This is a
    /// separate axis from the bulk sensitivity gate every listing applies: a
    /// Normal drawer can still be Private, so only this filter keeps it out.
    Exportable,
}
