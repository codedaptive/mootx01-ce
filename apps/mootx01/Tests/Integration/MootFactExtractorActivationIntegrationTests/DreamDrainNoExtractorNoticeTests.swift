#if os(macOS) && canImport(CoreAI)
import Foundation
import Synchronization
import Testing
@testable import GeniusLocusKit
@testable import MootFactExtractorActivation
@testable import mootx01

private final class NoticeLog: Sendable {
    let lines = Mutex<[String]>([])
}

@Suite("Dream and drain missing extractor notices")
struct DreamDrainNoExtractorNoticeTests {
    @Test(arguments: [
        ("dream", EstatePreferenceValue.on),
        ("dream", EstatePreferenceValue.off),
        ("drain", EstatePreferenceValue.on),
        ("drain", EstatePreferenceValue.off),
    ])
    func missingExtractorNotice(row: (command: String, setting: EstatePreferenceValue)) async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("no-extractor-\(UUID().uuidString)")
        let bin = root.appendingPathComponent("bin")
        try FileManager.default.createDirectory(at: bin, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let executable = bin.appendingPathComponent("mootx01")
        let slot = ProcessModelRuntime.MootAIChildSlot()
        let captured = NoticeLog()
        let log: @Sendable (String) -> Void = { line in captured.lines.withLock { $0.append(line) } }

        try await DreamRefusalFixture.withEstate(root: root) { kit, handle in
            try await kit.provisionPreference(.factExtraction, row.setting, for: handle, now: DreamRefusalFixture.now)
            try await kit.provisionPreference(.factExtractor, .nuextract, for: handle, now: DreamRefusalFixture.now)
            if row.command == "dream" {
                try await DreamCommand.payModelBatches(kit: kit, handle: handle, settingsDirectory: root,
                    executableURL: executable, now: DreamRefusalFixture.now, mootai: slot, log: log)
            } else {
                await DrainCommand.activateFactExtraction(kit: kit, handle: handle, settingsDirectory: root,
                    executableURL: executable, mootai: slot, log: log)
            }
            let lines = captured.lines.withLock { $0 }
            if row.setting == .on {
                let notice = row.command == "dream"
                    ? "mootx01 dream: fact extraction is on but no extractor is available, so signal 14 is inactive"
                    : "mootx01 drain: fact extraction is on but no extractor is available, so signal 14 is inactive"
                #expect(lines.filter { $0 == notice }.count == 1)
            } else {
                #expect(!lines.contains { $0.contains("signal 14") })
            }
        }
    }
}
#endif
