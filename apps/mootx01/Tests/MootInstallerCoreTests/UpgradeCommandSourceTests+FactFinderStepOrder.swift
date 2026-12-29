// UpgradeCommandSourceTests+FactFinderStepOrder.swift
//
// The fact-finder line's steps run after the 1.1.x line's, in a fixed order.
// Part of the UpgradeCommandSourceTests suite (described in UpgradeCommandSourceTests.swift).

import Foundation
import Testing

extension UpgradeCommandSourceTests {

    @Test("the fact source re-grade repair runs directly after the vault-class backfill")
    func factSourceRegradeRepairFollowsVaultClassBackfill() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        let steps = ["runSchemaUpgrade(", "runMatrixRecordsUpgrade(", "runPreferenceTableMigration(",
                     "runVaultClassBackfill(", "runSearchProjectionBackfill(",
                     "runSSCFactsBackfill(", "runWholeRecordVacuum("]
        var calls: [Range<String.Index>] = []
        var cursor = source.startIndex
        while let found = source.range(of: "await runFactSourceRegradeRepair(estate: estate", range: cursor..<source.endIndex) {
            calls.append(found); cursor = found.upperBound
        }
        #expect(calls.count == 1, "one production dispatcher call expected; route order is behaviorally gated")
        for call in calls {
            let previous = steps.compactMap { step in
                source[..<call.lowerBound].range(of: step, options: .backwards).map { ($0.lowerBound, step) }
            }.max { $0.0 < $1.0 }
            #expect(previous?.1 == "runVaultClassBackfill(", "the repair must follow the vault-class backfill")
        }
    }

    @Test("template fact re-projection runs after the vector reclaim at every call site")
    func templateFactReprojectionRunsLast() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        let steps = ["runSchemaUpgrade(", "runMatrixRecordsUpgrade(", "runVaultClassBackfill(",
                     "runSearchProjectionBackfill(", "runWholeRecordVacuum(", "runSharedContentReclaimIfPending(",
                     "runSSCFactsBackfill(", "runDensePoolingConvergence(", "runSpanEncodeBackfill(", "runVectorReclaim("]
        var calls: [Range<String.Index>] = []
        var cursor = source.startIndex
        while let found = source.range(of: "runTemplateFactReprojection(estate: estate", range: cursor..<source.endIndex) {
            calls.append(found); cursor = found.upperBound
        }
        #expect(calls.count == 1, "one production dispatcher call expected; route order is behaviorally gated")
        for call in calls {
            let before = source[..<call.lowerBound]
            let previous = steps.compactMap { step in before.range(of: step, options: .backwards).map { ($0.lowerBound, step) } }
                .max { $0.0 < $1.0 }
            #expect(previous?.1 == "runVectorReclaim(", "re-projection must follow the vector reclaim")
            let after = source[call.upperBound...]
            let sequence = after[..<(after.firstIndex(of: "}") ?? after.endIndex)]
            for step in steps {
                #expect(!sequence.contains(step), "\(step) runs after the re-projection")
            }
        }
    }

    @Test("the derivation quality rank step rewinds the acceptance cursor after the spellings")
    func rankStepRewindsTheAcceptanceCursor() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        let step = try #require(source.range(of: "private func runDerivationQualityRankBackfill("))
        let end = try #require(source.range(of: "private func runCanonicalPayloadConvergence(", range: step.upperBound..<source.endIndex))
        let body = source[step.upperBound..<end.lowerBound]
        let spellings = try #require(body.range(of: "normalizeDerivationOutcomeSpellings(kit: kit, handle: handle, admission: admission)"))
        let rewind = try #require(body.range(of: "kit.rewindDerivationAcceptance(handle)"), "the step must rewind the cursor")
        let close = try #require(body.range(of: "kit.close(handle)"))
        #expect(spellings.upperBound <= rewind.lowerBound && rewind.upperBound <= close.lowerBound)
    }

    @Test("reclaim, rank backfill, payload convergence, model packages, then re-projection, adjacent at every call site")
    func payloadConvergenceAndModelInstallRunDirectlyBeforeReprojection() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        var calls: [Range<String.Index>] = []
        var cursor = source.startIndex
        while let found = source.range(of: "runTemplateFactReprojection(estate: estate", range: cursor..<source.endIndex) {
            calls.append(found); cursor = found.upperBound
        }
        #expect(calls.count == 1, "one production dispatcher call expected; route order is behaviorally gated")
        for call in calls {
            let before = source[..<call.lowerBound]
            let convergence = try #require(before.range(of: "runCanonicalPayloadConvergence(estate: estate", options: .backwards))
            let models = try #require(before.range(of: "runModelPackagesInstall(estate: estate)", options: .backwards))
            try #require(convergence.lowerBound < models.lowerBound, "the model package install must follow the convergence")
            // No other step call sits between the convergence, the model install and the re-projection.
            #expect(!source[convergence.upperBound..<models.lowerBound].contains("(estate: estate"),
                    "a step runs between the convergence and the model package install")
            #expect(!source[models.upperBound..<call.lowerBound].contains("(estate: estate"),
                    "a step runs between the model package install and the re-projection")
            let backfill = try #require(before.range(of: "runDerivationQualityRankBackfill(estate: estate", options: .backwards))
            try #require(backfill.lowerBound < convergence.lowerBound, "the convergence must follow the rank backfill")
            #expect(!source[backfill.upperBound..<convergence.lowerBound].contains("(estate: estate"),
                    "a step runs between the rank backfill and the convergence")
            let reclaim = try #require(before.range(of: "runVectorReclaim(", options: .backwards))
            try #require(reclaim.lowerBound < backfill.lowerBound, "the rank backfill must follow the vector reclaim")
            #expect(!source[reclaim.upperBound..<backfill.lowerBound].contains("(estate: estate"),
                    "a step runs between the vector reclaim and the rank backfill")
        }
    }
}
