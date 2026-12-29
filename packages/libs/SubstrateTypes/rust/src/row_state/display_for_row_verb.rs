use super::RowVerb;

impl std::fmt::Display for RowVerb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // English verb names used in user-facing error messages.
        // Match the token() strings in substrate_types exactly so log messages
        // and MCP error text agree.
        let name = match self {
            RowVerb::Capture        => "capture",
            RowVerb::Observe        => "observe",
            RowVerb::Mutate         => "mutate",
            RowVerb::Retract        => "retract",
            RowVerb::Promote        => "promote",
            RowVerb::Reject         => "reject",
            RowVerb::Supersede      => "supersede",
            RowVerb::Decay          => "decay",
            RowVerb::Expire         => "expire",
            RowVerb::Contest        => "contest",
            RowVerb::ResolveContest => "resolveContest",
            RowVerb::Tombstone      => "tombstone",
        };
        write!(f, "{name}")
    }
}
