
import struct ContextDistillLib.ReferenceExpansionLimits
import EideticLib
import Foundation
import LocusKit
import SubstrateTypes
import SynapseKit
import EngramLib
import SubstrateKernel
import SubstrateML

extension GeniusLocusKit {
    /// §5.2 defrag — compositionally cascade + re-consolidate; no third
    /// mechanism exists. Expunges the drifted vague item (the Part-3
    /// deletion cascade reverts every constituent to current-searchable in
    /// the same transaction), then re-runs one bounded sweep over the
    /// reverted pool. Rare-cadence policy (D10 trigger evaluation, D11
    /// scheduling) belongs to the maintenance caller; the verb itself is
    /// unconditional.
    @discardableResult
    public func defragVagueItem(
        handle: EstateHandle,
        vagueDrawerID: String,
        distillFn: @escaping @Sendable (DistillationInput) -> DistillationOutput,
        now: Date,
        config: ConsolidationConfig = ConsolidationConfig()
    ) async throws -> ConsolidationSweepReport {
        let outcome = try await expunge(handle, ExpungeFrame(
            rowID: vagueDrawerID,
            reason: "defrag: cluster drift exceeded the D10 threshold",
            confirmation: true), now: now)
        // Invariant (SPEC B-8b): an expunge that refused or skipped a
        // record is not a success. This path returns a
        // ConsolidationSweepReport, which cannot represent a partial cascade,
        // so a refusal or a skip must surface as an error rather than be
        // summarised away. Vague items are machine-generated and their
        // lineage should never contain a row that was ever accepted; if one
        // does (a user accepted a vague revision), the storage expunge
        // preserves it (LocusKit S-3) and defrag stops before re-consolidating. A
        // vague item that was itself ever accepted is refused outright and
        // the expunge above throws. A vague item, or a lineage member, above
        // the daemon's `.elevated` unlock is skipped by the storage tombstone
        // (LOCUSKIT_SPEC § B-8c) and defrag stops the same way.
        // The defrag frame is not exportable-only, so `skippedNotExportable`
        // is zero here; it is checked with the other counts so no skip of any
        // kind is summarised as a complete cascade.
        guard outcome.refusedSiblingIDs.isEmpty, outcome.skippedAboveUnlock == 0,
              outcome.skippedNotExportable == 0 else {
            throw VerbError.underlyingEstateFailure(
                verb: "expunge",
                reason: "defrag expunge of vague drawer \(vagueDrawerID) was partial: "
                    + "\(outcome.refusedSiblingIDs.count) lineage sibling(s) "
                    + "refused (ever accepted, an id that is not a UUID, or refused by the gate) and preserved "
                    + "(\(outcome.refusedSiblingIDs.joined(separator: ", "))), "
                    + "\(outcome.skippedAboveUnlock) record(s) skipped above the unlock, "
                    + "\(outcome.skippedNotExportable) skipped as not public; "
                    + "the vague cascade cannot complete"
            )
        }
        return try await consolidationSweepReport(
            handle: handle, distillFn: distillFn, now: now, config: config)
    }
}
