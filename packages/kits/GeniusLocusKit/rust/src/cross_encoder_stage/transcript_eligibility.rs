// TranscriptEligibility: the source-based transcript admission classes.

/// Source-based transcript admission. A declared transcript kind is
/// authoritative; legacy content must be a complete sequence of role turns.
/// Continuation lines belong to the preceding turn, so quoted dialogue and
/// prose-first documents cannot qualify by mentioning role labels later.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptEligibility {
    DeclaredTranscript,
    LegacyRoleTurns,
    NotTranscript,
}
