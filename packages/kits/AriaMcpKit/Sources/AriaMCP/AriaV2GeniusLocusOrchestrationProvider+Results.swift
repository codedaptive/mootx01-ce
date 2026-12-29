// AriaV2GeniusLocusOrchestrationProvider+Results.swift — engine results projected into the typed v2 values.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension AriaV2GeniusLocusOrchestrationProvider {
    static func report(_ report: BenchmarkReport) -> AriaV2BenchmarkReport {
        .init(
            branchID: report.branchID,
            queryCount: report.queryCount,
            recallOverlap: Double(report.recallOverlap),
            recallPrecision: Double(report.recallPrecision),
            meanReciprocalRank: Double(report.meanReciprocalRank),
            notFoundInBranch: report.notFoundInBranch,
            newInBranch: report.newInBranch,
            evaluatedAt: ISO8601DateFormatter().string(from: report.evaluatedAt)
        )
    }

    static func compactMemory(_ drawer: Drawer) throws -> AriaV2CompactMemory {
        guard let memoryID = UUID(uuidString: drawer.id),
              [.normal, .elevated].contains(Sensitivity.failClosed(provenance: drawer.provenance))
        else {
            throw AriaV2OrchestrationLowerError.invalidLowerIdentity(drawer.id)
        }
        return .init(
            memoryID: memoryID,
            // 512-scalar compact form is the frozen v2 contract.
            subject: drawer.subject.map { AriaV2Envelope.compactText($0) },
            provenance: String(describing: drawer.sourceType).lowercased(),
            // context carries the drawer's subject so every compact row exposes the
            // one-sentence assertion the user filed, matching the search-path shape.
            context: drawer.subject.map { AriaV2Envelope.compactText($0) },
            excerpt: drawer.content,
            eventTime: drawer.eventTime)
    }

    private static func discardStatus(_ status: MigrationDiscardStatus) -> AriaV2DiscardOutcomeStatus {
        switch status {
        case .discarded: return .discarded
        case .alreadyDiscarded: return .alreadyDiscarded
        case .winnerSkipped: return .winnerSkipped
        case .unknown: return .unknown
        case .failed: return .failed
        }
    }

    /// The cleanup projection of a confirmation: the ids CognitionKit reports as
    /// discarded (or already discarded), and one outcome per distinct id.
    static func receipt(
        promoted: UUID?,
        outcomes: [MigrationDiscardOutcome]
    ) -> AriaV2MigrationConfirmationData {
        .init(
            promotedBranchID: promoted,
            discardedBranchIDs: outcomes.compactMap { outcome in
                switch outcome.status {
                case .discarded, .alreadyDiscarded: return outcome.branchID
                case .winnerSkipped, .unknown, .failed: return nil
                }
            },
            discardOutcomes: outcomes.map {
                .init(branchID: $0.branchID, status: Self.discardStatus($0.status))
            }
        )
    }

    /// Maps a CognitionKit confirmation failure onto the adapter's typed errors.
    /// The action text names its cause: a `discard ` action is a discard refusal,
    /// and the two `promote` forms name the winner. Anything else is returned
    /// unchanged, so it is never reported as a different failure.
    static func confirmationFailure(_ error: RecipeError, winner: UUID?) -> any Error {
        switch error {
        case .silentConceptLoss:
            // A marked winner is still active, so the pre-check passes it and
            // CognitionKit refuses it here: disqualified, not terminal.
            guard let winner else { return error }
            return AriaV2OrchestrationLowerError.disqualifiedMigrationBranch(winner)
        case .userConfirmationRequired(let action):
            if action.hasPrefix("discard ") {
                return AriaV2OrchestrationLowerError.migrationConfirmationRefused(action: action)
            }
            guard let winner else { return error }
            if action.hasPrefix("promote unknown branch ") {
                return AriaV2OrchestrationLowerError.unknownMigrationBranch(winner)
            }
            let terminalMarker = " in terminal status "
            if action.hasPrefix("promote branch "), let marker = action.range(of: terminalMarker) {
                return AriaV2OrchestrationLowerError.terminalMigrationBranch(
                    winner, status: String(action[marker.upperBound...]))
            }
            return error
        default:
            return error
        }
    }
}
