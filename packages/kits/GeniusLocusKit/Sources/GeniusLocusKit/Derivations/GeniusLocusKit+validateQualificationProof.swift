import ConvergenceKit
import FactExtractionKit
import Foundation
import LatticeLib
import LocusKit
import os
import PersistenceKit
import QueueKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Internal (not private) so the receiver gate drives it directly
    /// (`P14DerivationSyncTests.qualificationProofChecksTheCitedQualification`,
    /// `ExclusionReasonCrossPortTests`) and this device's typed fact
    /// publisher checks its own receipts with it inside its guarded
    /// transaction (`FactDerivationAdapter.publishTypedAttempt`). Every exclusion and template selection the reason cites must
    /// be a durable decision accepted here for these exact source bytes,
    /// shapes and ranges. The reason is read through the exclusion grammar
    /// (`ExclusionReason`). Reads go through `rows`, so a caller in a
    /// transaction sees its own writes. `policies` is the receiver's
    /// contract; nil (the local producer) skips the policy lookup on each
    /// receipt.
    ///
    /// A cited digest with no acceptance pointer here (the receipt has not
    /// arrived, or it sorts after this result and has not been scanned yet)
    /// is `.waiting`, never `.refused`. So is a dangling pointer, whose result
    /// row is gone (the receipt was accepted here and later discarded or
    /// retracted by sync), which the dangling-pointer scan may restore. The
    /// acceptance cursor checks a waiting result again on its next lap
    /// (`reconcileDerivedArtifacts`). Any check that fails on what is present
    /// refuses, and a refusal anywhere in the reason wins over a missing
    /// receipt elsewhere in it.
    internal static func validateQualificationProof(_ result: DerivationResult,
                                           rows: any RowStore,
                                           policies: DerivationReceiverPolicies?,
                                           sourceUTF8ByteCount: Int) async throws -> QualificationProofCheck {
        guard let reason = result.coverage.reason else { return .valid }
        guard let (clauses, selections) = ExclusionReason.parse(reason)?.parts else { return .refused }
        let sourceDigest = try result.workKey.sourceRevision.digest()
        // The receipt accepted here for `digest`. No pointer, or a dangling
        // pointer whose result row is gone, is a receipt not accepted yet.
        // (`derivation_acceptance` never syncs: a pointer is written only
        // when this device accepts a row it holds.)
        // A pointer that names another source revision is refused: the
        // digest covers the source revision, so it cannot be this receipt.
        enum Cited { case accepted(DerivationResult), notYet, refused }
        func accepted(_ digest: String) async throws -> Cited {
            let pointers = try await rows.query(table: "derivation_acceptance",
                where: .eq(Column(table: "derivation_acceptance", name: "work_key_digest"), .text(digest)),
                orderBy: [], limit: 1, offset: nil)
            guard let pointer = pointers.first else { return .notYet }
            guard pointer["source_revision_digest"] == .text(sourceDigest),
                  case let .text(id)? = pointer["result_id"] else { return .refused }
            return try await DerivationStore.readResult(id: id, in: rows).map { .accepted($0) } ?? .notYet
        }
        let workShapes = Set(result.coverage.requestedShapeIDs.map { Array($0.utf8) })
        // Set when a cited receipt is not accepted here yet; returned only
        // once every check on what is present has passed.
        var waits = false
        for clause in clauses {
            // A scoped clause's ranges must lie in the source; a whole clause covers it.
            let required: [SourceByteRange]
            if let scope = clause.scope {
                guard scope.allSatisfy({ $0.end <= sourceUTF8ByteCount }) else { return .refused }
                required = scope
            } else {
                required = [SourceByteRange(start: 0, end: sourceUTF8ByteCount)]
            }
            guard clause.shapes.allSatisfy({ workShapes.contains(Array($0.utf8)) }) else { return .refused }
            let qualified: DerivationResult
            switch try await accepted(clause.digest) {
            case .accepted(let receipt): qualified = receipt
            case .notYet: waits = true; continue
            case .refused: return .refused
            }
            guard (try? qualified.workKey.digest()).map({ ReceivedText.equal($0, clause.digest) }) == true,
                  qualified.workKey.taskID == FactQualificationDerivation.taskID,
                  qualified.outcome == .filteredNegative,
                  qualified.workKey.sourceRevision == result.workKey.sourceRevision,
                  qualified.artifactRefs.isEmpty,
                  policies.map({ $0.policy(for: qualified) != nil }) ?? true else { return .refused }
            if clause.scope != nil {
                guard let scope = qualified.coverage.qualificationScope(sourceUTF8ByteCount: sourceUTF8ByteCount),
                      required == [scope] else { return .refused }
            } else {
                guard qualified.coverage.validates(sourceUTF8ByteCount: sourceUTF8ByteCount, outcome: qualified.outcome)
                else { return .refused }
            }
            for shape in clause.shapes {
                guard qualified.coverage.requestedShapeIDs.contains(where: { ReceivedText.equal($0, shape) }),
                      let covered = qualified.coverage.coveredRangesByShape.first(where: { ReceivedText.equal($0.key, shape) }),
                      covered.value == required else { return .refused }
            }
        }
        // In UTF-8 key byte order, so a reason gives one outcome.
        for (digest, coverage) in selections.sorted(by: { Array($0.key.utf8).lexicographicallyPrecedes(Array($1.key.utf8)) }) {
            guard coverage.templateSelectionScope(sourceUTF8ByteCount: sourceUTF8ByteCount) != nil else { return .refused }
            let receipt: DerivationResult
            switch try await accepted(digest) {
            case .accepted(let accepted): receipt = accepted
            case .notYet: waits = true; continue
            case .refused: return .refused
            }
            guard (try? receipt.workKey.digest()).map({ ReceivedText.equal($0, digest) }) == true,
                  receipt.workKey.sourceRevision == result.workKey.sourceRevision,
                  receipt.workKey.taskID == FactQualificationDerivation.taskID,
                  receipt.workKey.semanticRecipeID == FactQualificationDerivation.semanticRecipeID,
                  receipt.workKey.catalogID == FactShapeCatalog.catalogID,
                  receipt.outcome == .completeEmpty, receipt.artifactRefs.isEmpty,
                  ReceivedText.equal(value: receipt.coverage, coverage),
                  policies.map({ $0.policy(for: receipt) != nil }) ?? true else { return .refused }
        }
        return waits ? .waiting : .valid
    }
}
