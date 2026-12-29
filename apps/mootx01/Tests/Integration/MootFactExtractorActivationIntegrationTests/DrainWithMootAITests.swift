#if os(macOS) && canImport(CoreAI)
import Foundation
import Synchronization
import Testing
@testable import GeniusLocusKit
@testable import MootFactExtractorActivation
@testable import mootx01

@Suite("Drain with mootai")
struct DrainWithMootAITests {
    @Test("configured lattice scorer installs the adjacent child")
    func configuredLatticeScorerInstallsTheAdjacentChild() async throws {
        let layout = try DreamRefusalFixture.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let slot = ProcessModelRuntime.MootAIChildSlot()
        let captured = DrainNoticeLog()
        let log: @Sendable (String) -> Void = { line in captured.lines.withLock { $0.append(line) } }
        try await DreamRefusalFixture.withEstate(root: layout.root) { kit, handle in
            try await kit.provisionPreference(.factExtraction, .off, for: handle, now: DreamRefusalFixture.now)
            try await DrainCommand.activateModelLanes(kit: kit, handle: handle, settingsDirectory: layout.root,
                executableURL: layout.binary, mootai: slot, log: log)
            #expect(!captured.lines.withLock { $0.contains { $0.hasPrefix("mootx01 drain: no mootai") || $0.hasPrefix("mootx01 drain: could not resolve the current executable") } })
            let child = try #require(slot.child)
            #expect(child.executableURL == layout.binary.deletingLastPathComponent().appendingPathComponent("mootai"))
        }
    }
}
#endif
