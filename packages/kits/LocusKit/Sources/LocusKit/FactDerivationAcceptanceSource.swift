/// Supplies the estate-format branch and raw acceptance pointer without LocusKit
/// reading either GeniusLocusKit table. The format answer is true iff the
/// `GLKEstateFormat` ledger is above 0 and the registered format is 1.11 or later;
/// a registered format whose row is missing or malformed throws. The pointer is
/// the raw `derivation_acceptance` row for the requested `work_key_digest`: its
/// `result_id` and `source_revision_digest`, nil when absent, with no other check.
/// Each filter or status-count operation reads the installed source once and
/// uses that snapshot throughout, even if another source is installed meanwhile.
public protocol FactDerivationAcceptanceSource: Sendable {
    /// Answers only the estate-format branch, throwing for a missing or malformed
    /// registered format row; no `GLKEstateFormat` ledger entry answers false.
    func carriesBindingProtocolByEstateFormat() async throws -> Bool

    /// Returns the raw acceptance row's pointer for this work key, or nil if absent,
    /// without applying any further acceptance or source checks.
    func acceptancePointer(workKeyDigest: String) async throws -> FactDerivationAcceptancePointer?
}
