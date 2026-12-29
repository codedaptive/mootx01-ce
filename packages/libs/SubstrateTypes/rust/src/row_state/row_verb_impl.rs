use super::RowVerb;

impl RowVerb {
    /// Verb name; these bytes feed the audit-gate content-ID and must not change.
    pub fn token(&self) -> &'static str {
        match self {
            RowVerb::Capture => "capture",
            RowVerb::Observe => "observe",
            RowVerb::Mutate => "mutate",
            RowVerb::Retract => "retract",
            RowVerb::Promote => "promote",
            RowVerb::Reject => "reject",
            RowVerb::Supersede => "supersede",
            RowVerb::Decay => "decay",
            RowVerb::Expire => "expire",
            RowVerb::Contest => "contest",
            RowVerb::ResolveContest => "resolveContest",
            RowVerb::Tombstone => "tombstone",
        }
    }
}
