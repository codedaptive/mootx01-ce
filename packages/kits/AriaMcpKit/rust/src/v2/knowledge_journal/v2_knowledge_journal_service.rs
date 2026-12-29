//! `V2KnowledgeJournalService`: admission first, then the lower.

/// Admission first (an authority refusal passes through with its own code),
/// then the lower. The two fact reads check the requested estate before the
/// lower; the other operations leave it to the lower's `validate_estate`.
pub struct V2KnowledgeJournalService<A,L>{pub(super) authority:A,pub(super) lower:L}
