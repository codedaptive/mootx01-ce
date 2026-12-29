#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import Foundation
import Testing
@testable import GeniusLocusKit
@testable import MootFactExtractorActivation
@testable import mootx01

/// A closed estate's preference read and fact extraction cycle report the retry line and fail the dream command.
/// The Rust twin is AriaMcpKit's `pay_model_batches` (outside this zone): its fact cycle stops on a closed estate
/// with `FactExtractionCycleError::EstateNotOpen`. AriaMcpKit's `DreamRunError::EstateNotOpen`
/// (rust/src/dream_runner/dream_run_error.rs) carries the step, and the Rust dream line
/// (rust/src/commands/dream_error_line.rs) prints the same closed-estate line naming it.
@Suite("Dream model batches with a closed estate")
struct DreamPayModelBatchesClosedEstateTests {
    @Test
    func closedEstatePreferenceRead() async throws {
        enum Finished: Error { case closedEstateTest }
        let layout = try DreamRefusalFixture.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let slot = ProcessModelRuntime.MootAIChildSlot()
        let captured = DrainNoticeLog()
        do {
            try await DreamRefusalFixture.withEstate(root: layout.root) { kit, handle in
                try await kit.close(handle)
                do {
                    try await DreamCommand.payModelBatches(kit: kit, handle: handle, settingsDirectory: layout.root,
                        executableURL: layout.binary, now: DreamRefusalFixture.now, mootai: slot,
                        log: { line in captured.lines.withLock { $0.append(line) } })
                    Issue.record("expected ExitCode.failure")
                } catch let exit as ExitCode {
                    #expect(exit == .failure)
                } catch {
                    Issue.record("expected ExitCode.failure, got \(error)")
                }
                #expect(captured.lines.withLock { $0 } == [
                    "mootx01 dream: ✗ fact-extraction preference read failed: estate \(handle.estateUUID.uuidString) is not open in this kit — run `mootx01 dream` to retry"
                ])
                // The fixture's error cleanup tolerates a handle already closed by the test.
                throw Finished.closedEstateTest
            }
        } catch Finished.closedEstateTest {
        }
    }

    @Test
    func closedEstateFactCycle() async throws {
        enum Finished: Error { case closedEstateTest }
        let layout = try DreamRefusalFixture.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let slot = ProcessModelRuntime.MootAIChildSlot()
        let captured = DrainNoticeLog()
        do {
            try await DreamRefusalFixture.withEstate(root: layout.root) { kit, handle in
                let extractor = try #require(FactExtractorBuilder.build(masterSetting: .on, extractorSetting: .nuextract,
                    settingsDirectory: layout.root, preferences: .unset, executableURL: layout.binary, mootai: slot))
                try await kit.close(handle)
                do {
                    try await DreamCommand.payFactExtractionBatch(extractor, kit: kit, handle: handle,
                        now: DreamRefusalFixture.now, log: { line in captured.lines.withLock { $0.append(line) } })
                    Issue.record("expected ExitCode.failure")
                } catch let exit as ExitCode {
                    #expect(exit == .failure)
                } catch {
                    Issue.record("expected ExitCode.failure, got \(error)")
                }
                #expect(captured.lines.withLock { $0 } == [
                    "mootx01 dream: ✗ fact extraction cycle failed: estate \(handle.estateUUID.uuidString) is not open in this kit — run `mootx01 dream` to retry"
                ])
                // The fixture's error cleanup tolerates a handle already closed by the test.
                throw Finished.closedEstateTest
            }
        } catch Finished.closedEstateTest {
        }
    }
}
#endif
