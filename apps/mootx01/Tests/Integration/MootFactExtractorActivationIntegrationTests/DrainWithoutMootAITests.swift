#if os(macOS) && canImport(CoreAI)
import AriaMCP
import Foundation
import Synchronization
import Testing
@testable import GeniusLocusKit
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport
@testable import mootx01

@Suite("Drain without mootai")
struct DrainWithoutMootAITests {
    @Test(arguments: [
        (true, nil, .nuextract, "mootx01 drain: no mootai beside the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed"),
        (false, nil, .nuextract, "mootx01 drain: could not resolve the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed"),
        (true, "w8a16", .nuextract, "mootx01 drain: no mootai beside the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed"),
        (false, "w8a16", .nuextract, "mootx01 drain: could not resolve the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed"),
        (true, nil, .apple, "mootx01 drain: no mootai beside the current executable; recall compression stays off, and the lattice-score lane stays owed"),
        (true, "w8a16", .apple, "mootx01 drain: no mootai beside the current executable; recall compression stays off, and the lattice-score lane stays owed"),
        (false, nil, .apple, "mootx01 drain: could not resolve the current executable; recall compression stays off, and the lattice-score lane stays owed"),
    ] as [(Bool, String?, EstatePreferenceValue, String)])
    func activateModelLanesWithoutMootAI(row: (hasExecutable: Bool, precision: String?, extractor: EstatePreferenceValue, notice: String)) async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("drain-no-mootai-\(UUID().uuidString)")
        let bin = root.appendingPathComponent("bin")
        try FileManager.default.createDirectory(at: bin, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let executable: URL? = row.hasExecutable ? bin.appendingPathComponent("mootx01") : nil
        if let precision = row.precision {
            let models = root.appendingPathComponent("models")
            _ = try otherCoreAIDescriptors(in: models)
            try Data(#"{"model":{"type":"WordPiece","vocab":{"[UNK]":100,"[CLS]":101,"[SEP]":102,"hello":104}}}"#.utf8)
                .write(to: models.appendingPathComponent("tokenizer.json"))
            let budget = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
                .appendingPathComponent("Fixtures/cl100k_base.tiktoken")
            try Data(contentsOf: budget).write(to: models.appendingPathComponent("cl100k_base.tiktoken"))
            let config = root.appendingPathComponent("config.json")
            var settings: [String: Any] = [:]
            settings["recall_compression"] = [
                "enabled": true, "model": "mbert", "precision": precision, "version": "v1",
                "coreai_asset": models.appendingPathComponent("mbert-w8a16.aimodel").path,
                "tokenizer_json": models.appendingPathComponent("tokenizer.json").path,
                "budget_tokenizer": models.appendingPathComponent("cl100k_base.tiktoken").path,
            ]
            try JSONSerialization.data(withJSONObject: settings).write(to: config)
        }
        let slot = ProcessModelRuntime.MootAIChildSlot()
        let captured = DrainNoticeLog()
        let log: @Sendable (String) -> Void = { line in captured.lines.withLock { $0.append(line) } }

        try await DreamRefusalFixture.withEstate(root: root) { kit, handle in
            try await kit.provisionPreference(.factExtraction, .on, for: handle, now: DreamRefusalFixture.now)
            try await kit.provisionPreference(.factExtractor, row.extractor, for: handle, now: DreamRefusalFixture.now)
            try await DrainCommand.activateModelLanes(kit: kit, handle: handle, settingsDirectory: root,
                executableURL: executable, mootai: slot, log: log)
            #expect(await RecallTokenScorerRegistry.shared.scorer(for: handle) == nil)
            try await kit.payDutyUntilSettled(.latticeScore, in: handle, now: DreamRefusalFixture.now)
            try await kit.payDutyUntilSettled(.factExtraction, in: handle, now: DreamRefusalFixture.now)

            let lines = captured.lines.withLock { $0 }
            let owedLines = [
                "mootx01 drain: no mootai beside the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed",
                "mootx01 drain: could not resolve the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed",
                "mootx01 drain: no mootai beside the current executable; recall compression stays off, and the lattice-score lane stays owed",
                "mootx01 drain: could not resolve the current executable; recall compression stays off, and the lattice-score lane stays owed",
            ]
            for owedLine in owedLines {
                #expect(lines.filter { $0 == owedLine }.count == (owedLine == row.notice ? 1 : 0))
            }
            let noticeCount = lines.filter {
                $0 == "mootx01 drain: fact extraction is on but no extractor is available, so signal 14 is inactive"
            }.count
            if row.extractor == .apple {
                // Apple Foundation Models availability depends on the host, so
                // the expected count asks the builder's own availability check.
                #expect(noticeCount == (FactExtractorBuilder.appleExtractorAvailable() ? 0 : 1))
            } else {
                #expect(noticeCount == 1)
            }
        }
    }

    @Test("staged NuExtract stays inactive without mootai")
    func stagedNuExtractStaysInactiveWithoutMootAI() async throws {
        let layout = try DreamRefusalFixture.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        try FileManager.default.removeItem(at: layout.binary.deletingLastPathComponent().appendingPathComponent("mootai"))
        let slot = ProcessModelRuntime.MootAIChildSlot()
        let captured = DrainNoticeLog()
        let log: @Sendable (String) -> Void = { line in captured.lines.withLock { $0.append(line) } }
        try await DreamRefusalFixture.withEstate(root: layout.root) { kit, handle in
            try await kit.provisionPreference(.factExtraction, .on, for: handle, now: DreamRefusalFixture.now)
            try await kit.provisionPreference(.factExtractor, .nuextract, for: handle, now: DreamRefusalFixture.now)
            try await DrainCommand.activateModelLanes(kit: kit, handle: handle, settingsDirectory: layout.root,
                executableURL: layout.binary, mootai: slot, log: log)
            let lines = captured.lines.withLock { $0 }
            #expect(lines.filter { $0 == "mootx01 drain: no mootai beside the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed" }.count == 1)
            #expect(lines.filter { $0 == "mootx01 drain: fact extraction is on but no extractor is available, so signal 14 is inactive" }.count == 1)
            await #expect(throws: Never.self) {
                try await kit.payDutyUntilSettled(.factExtraction, in: handle, now: DreamRefusalFixture.now)
            }
        }
    }
}
#endif
