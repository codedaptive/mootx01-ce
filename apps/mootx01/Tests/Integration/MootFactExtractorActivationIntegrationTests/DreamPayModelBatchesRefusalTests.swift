#if os(macOS) && canImport(CoreAI)
import Foundation
import QueueKit
import SubstrateTypes
import Testing
@_spi(Testing) @testable import GeniusLocusKit
@testable import MootFactExtractorActivation
@testable import mootx01

/// Rust twins: AriaMcpKit's pay_model_batches_refusal_tests.rs dream_refusal_model_batches (the fact-extraction row)
/// and pay_dream_duties_refusal_tests.rs dream_refusal_lattice (the lattice-score row).
/// The lattice duty failure twins pay_model_batches_refusal_tests.rs dream_refusal_model_batches_lattice_duty.
@Suite("mootx01 dream refused duty stamp passes up (payModelBatches)")
struct DreamPayModelBatchesRefusalTests {
    /// runDreamPass (DreamCommand+DreamPass.swift) calls payModelBatches unguarded, so a refused duty passes out of run(), which exits 1 (DreamDutyRefusalTests); run() itself is not driven.
    @Test(arguments: [DutyKind.factExtraction, DutyKind.latticeScore])
    func refusedStampPassesUp(_ duty: DutyKind) async throws {
        let layout = try DreamRefusalFixture.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let slot = ProcessModelRuntime.MootAIChildSlot()
        try await DreamRefusalFixture.withEstate(root: layout.root) { kit, handle in
            if duty == .factExtraction {
                try await kit.provisionPreference(.factExtraction, .on, for: handle, now: DreamRefusalFixture.now)
                let extractor = try #require(FactExtractorBuilder.build(masterSetting: .on, extractorSetting: .nuextract,
                    settingsDirectory: layout.root, preferences: .unset, executableURL: layout.binary, mootai: slot))
                let spec = extractor.spec
                try await kit.permitFactExtractionForTesting(for: handle, now: DreamRefusalFixture.now)
                _ = try await kit.activateFactExtractor(extractor,
                    recipeID: "\(spec.providerID):\(spec.modelID):\(spec.modelVersion)", for: handle)
                #expect(try await kit.factExtractionWorkStatus(handle, now: DreamRefusalFixture.now).runnable == 1)
            } else {
                try await kit.provisionPreference(.factExtraction, .off, for: handle, now: DreamRefusalFixture.now)
                let activation = try #require(LatticeScorerBuilder.build(settingsDirectory: layout.root,
                    executableURL: layout.binary, mootai: slot))
                try await kit.activateLatticeScorer(activation, for: handle)
                #expect(try await kit.latticeScoreOwedCount(handle) == 1)
            }
            try await kit.setDreamingHLCForTesting(
                HLCGenerator(nodeID: 1, lastPhysical: Int64.max, lastLogical: Int32.max), for: handle)
            do {
                try await DreamCommand.payModelBatches(kit: kit, handle: handle, settingsDirectory: layout.root,
                    executableURL: layout.binary, now: DreamRefusalFixture.now, mootai: slot)
                Issue.record("expected a refused duty stamp")
            } catch let refusal as DreamDutyRefusal {
                #expect(refusal == DreamDutyRefusal(duty: duty))
            }
            if duty == .factExtraction {
                let (queue, _) = try await kit.ensureDreamingQueue(for: handle)
                #expect(try await queue.pendingCount(stream: DutyKind.factExtraction.streamID) == 0)
            }
        }
    }

    @Test
    func latticeDutyFailurePassesUp() async throws {
        let layout = try DreamRefusalFixture.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let slot = ProcessModelRuntime.MootAIChildSlot()
        try await DreamRefusalFixture.withEstate(root: layout.root) { kit, handle in
            try await kit.provisionPreference(.factExtraction, .off, for: handle, now: DreamRefusalFixture.now)
            let activation = try #require(LatticeScorerBuilder.build(settingsDirectory: layout.root,
                executableURL: layout.binary, mootai: slot))
            try await kit.activateLatticeScorer(activation, for: handle)
            #expect(try await kit.latticeScoreOwedCount(handle) > 0)
            do {
                try await DreamCommand.payModelBatches(kit: kit, handle: handle, settingsDirectory: layout.root,
                    executableURL: layout.binary, now: DreamRefusalFixture.now, mootai: slot)
                Issue.record("expected a lattice duty failure")
            } catch is DreamDutyRefusal {
                Issue.record("expected a lattice duty failure, not a refusal")
            } catch let GeniusLocusKitError.underlyingEstateFailure(reason) {
                #expect(reason.hasPrefix("duty lattice-score: lattice batch: "))
            } catch {
                Issue.record("expected an underlying estate failure, got \(error)")
            }
            #expect(FileManager.default.fileExists(atPath: layout.binary.deletingLastPathComponent()
                .appendingPathComponent("mootai.launches").path), "the lattice batch launched mootai")
        }
    }
}
#endif
