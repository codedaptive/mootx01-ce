/// The receiver gate that decided one `acceptTransferredDerivation`, with the
/// disposition it returned. Debug builds keep the last one per estate
/// (`receiverAcceptanceDecision(for:)`), so a test can name the gate behind a
/// disposition without redoing the receiver's checks. Rust twin:
/// `ReceiverAcceptanceDecision` in `rust/src/derivations/receiver_acceptance_decision.rs`.
@_spi(Testing) public struct ReceiverAcceptanceDecision: Equatable, Sendable {
    public enum Stage: String, Sendable {
        /// The result row: missing (waiting), or unreadable or naming one artifact
        /// twice (invalid, reason `duplicate artifact`).
        case result
        /// Another estate's result, or no receiver policy accepts it (refused).
        case policy
        /// The source drawer row: missing (waiting) or unreadable (invalid).
        case source
        /// The source is not eligible for the result's task (refused).
        case eligibility
        /// The source does not authorize the result (refused).
        case authorization
        /// The source changed since the result's revision (stale).
        case sourceRevision
        /// The work key already accepts this result (retained).
        case alreadyAccepted
        /// `DerivationStore.prepare` did not make it ready; `reason` is its reason.
        case prepare
        /// The receiver's stored fact rows do not yet agree with the artifact (waiting),
        /// before the commit or, with reason `in transaction`, inside it.
        case factRows
        /// The qualification proof a fact result needs (waiting or refused).
        case qualificationProof
        /// The fact result's context revision names no content kind (invalid).
        case contentKind
        /// The source re-read inside the commit's transaction is missing or
        /// unreadable (stale).
        case sourceRecheck
        /// `DerivationStore.commit` selected, retained or refused the result.
        case commit
        /// LocusKit's audit gate refused the fact refresh (refused).
        case refreshGate
    }

    public let stage: Stage
    public let disposition: DerivationDisposition
    public let reason: String?

    init(_ stage: Stage, _ disposition: DerivationDisposition, reason: String? = nil) {
        self.stage = stage; self.disposition = disposition; self.reason = reason
    }
}
