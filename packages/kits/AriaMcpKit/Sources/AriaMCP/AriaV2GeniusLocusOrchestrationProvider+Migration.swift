// AriaV2GeniusLocusOrchestrationProvider+Migration.swift — migration run and confirmation.

import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension AriaV2GeniusLocusOrchestrationProvider {
    public func runMigration(
        _ request: AriaV2RunMigrationRequest,
        context: AriaV2OrchestrationContext
    ) async throws -> AriaV2MigrationData {
        try requireSelectedEstate(context)
        let origin = ExternalCorpus(
            name: request.corpusName,
            entries: request.entries.map { .init(id: $0.id, content: $0.content, tags: $0.tags) }
        )
        let plans = try request.plans.map { plan in
            MigrationPlan(
                name: plan.name,
                room: plan.room,
                latticeCode: plan.latticeCode,
                embeddingModelID: plan.embeddingModelID,
                sensitivity: try Self.sensitivity(plan.sensitivity)
            )
        }
        // MigrationBenchmark evaluates candidate COW branches and marks the
        // disqualified ones. It never promotes and never discards: a discard-only
        // confirmation (no winner) releases the disqualified branches.
        let output = try await MigrationBenchmark().run(
            input: .init(origin: origin, plans: plans, now: context.now()), estate: handle, kit: kit)
        return .init(
            reports: output.benchmarkReports.map(Self.report),
            winnerBranchID: output.comparisonReport.winnerBranchID,
            winnerPlanName: output.comparisonReport.winnerPlanName,
            rankings: output.comparisonReport.rankings.map {
                AriaV2MigrationRanking(
                    branchID: $0.branchID,
                    planName: $0.planName,
                    combinedScore: Double($0.combinedScore),
                    recallOverlap: Double($0.recallOverlap),
                    meanReciprocalRank: Double($0.meanReciprocalRank)
                )
            },
            disqualified: output.comparisonReport.disqualified.map {
                AriaV2DisqualifiedMigration(branchID: $0.branchID, planName: $0.planName, lostConcepts: $0.lostConcepts)
            }
        )
    }

    /// Promotes the named winner and discards the named losers. With no winner
    /// it is a discard-only confirmation: it discards the named branches, which
    /// CognitionKit accepts only when they are disqualified, and promotes nothing.
    public func confirmMigration(
        _ request: AriaV2ConfirmMigrationRequest,
        context: AriaV2OrchestrationContext
    ) async throws -> AriaV2MigrationConfirmationData {
        try requireSelectedEstate(context)
        guard let winnerID = request.winnerBranchID else {
            do {
                let outcomes = try await MigrationBenchmark().confirmDiscard(
                    branchIDs: request.discardBranchIDs, kit: kit, now: context.now())
                return Self.receipt(promoted: nil, outcomes: outcomes)
            } catch let error as RecipeError {
                throw Self.confirmationFailure(error, winner: nil)
            }
        }
        guard let winner = await kit.branchHandle(for: winnerID) else {
            throw AriaV2OrchestrationLowerError.unknownMigrationBranch(winnerID)
        }
        switch winner.status {
        case .active:
            break
        case .discarded:
            throw AriaV2OrchestrationLowerError.disqualifiedMigrationBranch(winnerID)
        case .won, .merged:
            throw AriaV2OrchestrationLowerError.terminalMigrationBranch(
                winnerID, status: winner.status.rawValue)
        }

        do {
            let outcomes = try await MigrationBenchmark().confirmPromotion(
                winnerBranchID: winnerID,
                discardBranchIDs: request.discardBranchIDs,
                estate: handle,
                kit: kit,
                now: context.now()
            )
            // Promotion has already succeeded here.  A loser cleanup failure is
            // represented by its observed outcome; it must not erase winner identity.
            return Self.receipt(promoted: winnerID, outcomes: outcomes)
        } catch let error as RecipeError {
            throw Self.confirmationFailure(error, winner: winnerID)
        }
    }
}
