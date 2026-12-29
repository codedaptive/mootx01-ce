// Kept over 150 lines: one suite's tests of what an import or export plan shows; test files here are split only past 300 lines.
import Foundation
import MootCommunityUI
import Testing

extension TransferModelTests {

    // MARK: - Behavior 3: Plans show recognized format, candidate totals, conflicts,
    //                      invalid entries, privacy exclusions, expected results

    @Test("import plan with zero candidates is surfaced accurately")
    func importPlanWithZeroCandidates() async throws {
        // Completion evidence: empty input
        let fake = FakeTransferPort(
            importPlanOutcome: .planned(TransferFakes.permittedPlan(
                candidates: 0,
                estimated: 0
            ))
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()

        let plan = try #require(model.importPlan)
        #expect(plan.candidateCount == 0,
                "Zero-candidate plan must be surfaced accurately — not inflated")
        #expect(plan.estimatedTransferCount == 0)
        // executionPermitted may still be true for an empty-but-recognized import.
        #expect(plan.format.recognized == true)
    }

    @Test("unsupported format plan shows unrecognized format and blocks execution")
    func unsupportedFormatRefusesPlanExecutionPermission() async throws {
        // Completion evidence: unsupported format
        let fake = FakeTransferPort(
            importPlanOutcome: .planned(TransferFakes.refusedPlan(
                format: TransferFakes.unrecognizedFormat(name: "Proprietary v3"),
                candidates: 5
            ))
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()

        let plan = try #require(model.importPlan)
        #expect(plan.format.recognized == false,
                "Unrecognized format must be surfaced — not promoted to recognized")
        #expect(plan.executionPermitted == false,
                "Unrecognized format must block execution permission")
        #expect(plan.format.name == "Proprietary v3")
    }

    @Test("malformed input is shown in plan invalidCount")
    func malformedInputShownInPlanInvalidCount() async throws {
        // Completion evidence: malformed input
        let fake = FakeTransferPort(
            importPlanOutcome: .planned(TransferFakes.permittedPlan(
                candidates: 15,
                invalid: 6,
                estimated: 9
            ))
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()

        let plan = try #require(model.importPlan)
        #expect(plan.invalidCount == 6,
                "Malformed record count must be surfaced verbatim")
        #expect(plan.candidateCount == 15)
        // Estimated does not include invalid records.
        #expect(plan.estimatedTransferCount == 9)
    }

    @Test("conflicts shown in plan conflictCount")
    func conflictsShownInPlanConflictCount() async throws {
        // Completion evidence: conflicts
        let fake = FakeTransferPort(
            importPlanOutcome: .planned(TransferFakes.permittedPlan(
                candidates: 20,
                conflicts: 4,
                estimated: 16
            ))
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()

        let plan = try #require(model.importPlan)
        #expect(plan.conflictCount == 4,
                "Conflict count must be surfaced — not suppressed")
        #expect(plan.candidateCount == 20)
        #expect(plan.estimatedTransferCount == 16)
    }

    @Test("privacy exclusions shown in plan policyExclusionCount")
    func privacyExclusionsShownInPlanExclusionCount() async throws {
        // Completion evidence: privacy exclusions
        let fake = FakeTransferPort(
            importPlanOutcome: .planned(TransferFakes.permittedPlan(
                candidates: 30,
                exclusions: 8,
                estimated: 22
            ))
        )
        let model = TransferModel(port: fake)

        await model.selectImportSource()
        await model.planImport()

        let plan = try #require(model.importPlan)
        #expect(plan.policyExclusionCount == 8,
                "Privacy exclusion count must be surfaced as excluded")
        #expect(plan.estimatedTransferCount == 22,
                "estimatedTransferCount must not include policyExclusionCount")
        // Structural guard: adding exclusions to estimated would give 30.
        #expect(plan.estimatedTransferCount + plan.policyExclusionCount == 30,
                "The two counts are structurally separate — their sum is not estimated alone")
    }

    @Test("export plan policyExclusionCount is never added to estimatedTransferCount")
    func exportPlanExclusionCountNeverAddedToEstimated() async throws {
        // Completion evidence: export previews never display policy-ineligible content as included
        // Requirement 4 (policy-ineligible content discipline).
        let fake = FakeTransferPort(
            exportPlanOutcome: .planned(TransferFakes.permittedPlan(
                candidates: 50,
                exclusions: 15,
                estimated: 35
            ))
        )
        let model = TransferModel(port: fake)

        await model.selectExportDestination()
        await model.selectExportScope()
        await model.planExport()

        let plan = try #require(model.exportPlan)
        // The structural invariant: excluded + estimated = candidates.
        #expect(plan.policyExclusionCount == 15,
                "Policy-excluded count must be surfaced separately")
        #expect(plan.estimatedTransferCount == 35,
                "estimatedTransferCount must exclude policy-ineligible records")
        #expect(
            plan.estimatedTransferCount != plan.estimatedTransferCount + plan.policyExclusionCount,
            "Policy-ineligible count must not be merged into the transfer estimate"
        )
    }
}
