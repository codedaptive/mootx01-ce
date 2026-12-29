#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import Foundation
import NeuronKit
import SubstrateTypes
import Testing
@_spi(Testing) @testable import GeniusLocusKit
@testable import MootFactExtractorActivation
@testable import mootx01

@Suite("Dream pass ordering")
struct DreamPassOrderTests {
    @Test
    func closedEstateStopsBeforeModelBatches() async throws {
        enum Finished: Error { case closedEstateTest }
        let layout = try DreamRefusalFixture.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let captured = DrainNoticeLog()
        do {
            try await DreamRefusalFixture.withEstate(root: layout.root) { kit, handle in
                try await kit.close(handle)
                do {
                    try await DreamCommand.runDreamPass(
                        kit: kit, handle: handle, estateName: "dream-pass-order",
                        settingsDirectory: layout.root, executableURL: layout.binary,
                        now: DreamRefusalFixture.now, sessionID: UUID().uuidString.lowercased(),
                        mootai: ProcessModelRuntime.MootAIChildSlot(),
                        log: { line in captured.lines.withLock { $0.append(line) } })
                    Issue.record("expected ExitCode.failure")
                } catch let exit as ExitCode {
                    #expect(exit == .failure)
                } catch {
                    Issue.record("expected ExitCode.failure, got \(error)")
                }
                #expect(captured.lines.withLock { $0 } == [
                    "mootx01 dream: dreaming queue not mountable for estate 'dream-pass-order' — REM-ALPHA skipped",
                    "mootx01 dream: ✗ policy restore failed: estate \(handle.estateUUID.uuidString) is not open in this kit — run `mootx01 dream` to retry"
                ])
                // The fixture's error cleanup tolerates a handle already closed by the test.
                throw Finished.closedEstateTest
            }
        } catch Finished.closedEstateTest {
        }
    }

    @Test
    func refusedFactStampStopsAfterREM() async throws {
        let layout = try DreamRefusalFixture.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let slot = ProcessModelRuntime.MootAIChildSlot()
        let captured = DrainNoticeLog()
        try await DreamRefusalFixture.withEstate(root: layout.root) { kit, handle in
            try await kit.provisionPreference(.factExtraction, .on, for: handle, now: DreamRefusalFixture.now)
            let extractor = try #require(FactExtractorBuilder.build(
                masterSetting: .on, extractorSetting: .nuextract, settingsDirectory: layout.root,
                preferences: .unset, executableURL: layout.binary, mootai: slot))
            let spec = extractor.spec
            try await kit.permitFactExtractionForTesting(for: handle, now: DreamRefusalFixture.now)
            _ = try await kit.activateFactExtractor(extractor,
                recipeID: "\(spec.providerID):\(spec.modelID):\(spec.modelVersion)", for: handle)
            #expect(try await kit.factExtractionWorkStatus(handle, now: DreamRefusalFixture.now).runnable == 1)
            try await kit.setDreamingHLCForTesting(
                HLCGenerator(nodeID: 1, lastPhysical: Int64.max, lastLogical: Int32.max), for: handle)
            do {
                try await DreamCommand.runDreamPass(
                    kit: kit, handle: handle, estateName: "dream-pass-order",
                    settingsDirectory: layout.root, executableURL: layout.binary,
                    now: DreamRefusalFixture.now, sessionID: UUID().uuidString.lowercased(), mootai: slot,
                    log: { line in captured.lines.withLock { $0.append(line) } })
                Issue.record("expected a refused fact-extraction duty stamp")
            } catch let refusal as DreamDutyRefusal {
                #expect(refusal == DreamDutyRefusal(duty: .factExtraction))
            } catch {
                Issue.record("expected a fact-extraction refusal, got \(error)")
            }
            let state = try await EstateManifestDreamingPolicyStore(handle: handle, kit: kit).loadDaemonState()
            #expect(state?.lastThetaRunAt == DreamRefusalFixture.now)
            let lines = captured.lines.withLock { $0 }
            for laterStage in ["lattice", "subject backfill", "chest re-bin", "anomaly sweep",
                               "wing-lexicon", "room-topics", "span encode"] {
                #expect(!lines.contains { $0.localizedCaseInsensitiveContains(laterStage) })
            }
        }
    }
}
#endif
