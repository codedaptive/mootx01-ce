// receiver_acceptance_stage.rs: the receiver gate behind one acceptance decision.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReceiverAcceptanceStage {
    /// The result row: missing (waiting), or unreadable or naming one artifact
    /// twice (invalid, reason `duplicate artifact`).
    Result,
    /// Another estate's result, or no receiver policy accepts it (refused).
    Policy,
    /// The source drawer row: missing (waiting) or unreadable (invalid).
    Source,
    /// The source is not eligible for the result's task (refused).
    Eligibility,
    /// The source does not authorize the result (refused).
    Authorization,
    /// The source changed since the result's revision (stale).
    SourceRevision,
    /// The work key already accepts this result (retained).
    AlreadyAccepted,
    /// `DerivationStore::prepare` did not make it ready; `reason` is its reason.
    Prepare,
    /// The stored fact rows do not yet agree with the artifact (waiting),
    /// before the commit or, with reason `in transaction`, inside it.
    FactRows,
    /// The qualification proof a fact result needs (waiting or refused).
    QualificationProof,
    /// The fact result's context revision names no content kind (invalid).
    ContentKind,
    /// The source re-read inside the commit's transaction is missing or
    /// unreadable (stale).
    SourceRecheck,
    /// `DerivationStore::commit` selected, retained or refused the result.
    Commit,
    /// LocusKit's audit gate refused the fact refresh (refused).
    RefreshGate,
}
