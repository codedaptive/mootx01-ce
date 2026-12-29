import Foundation
import GeniusLocusKit
import Testing
@testable import mootx01

private final class ResumeObservations: @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [String] = []
    func append(_ line: String) { lock.withLock { recorded.append(line) } }
    var lines: [String] { lock.withLock { recorded } }
}

@Suite("SSC facts resume from estate debt file", .quietOutput)
struct SSCFactsResumeFileTests {
    @Test func resumesOnceAndRemovesDebtFile() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let estate = EstateRecord(name: "test", directory: directory, kind: .transient)
        let ledger = UpgradeCommand.sscDebtLedger(for: estate)
        let file = estate.pidURL.deletingLastPathComponent().appendingPathComponent("upgrade-owed.json")
        #expect(ledger.fileURL == file)
        try Data(#"{"owed":{"ssc-facts-backfill":["keyword-reindex"]},"version":1}"#.utf8).write(to: file)
        let observations = ResumeObservations()
        let first = try await SSCFactsConvergence.run(ledger: ledger, payFacts: { _ in 0 },
            reindexKeywords: { observations.append("reindex"); return .init(reindexed: 0, missing: 0) },
            basisRetrainOwed: { false }, payRetrain: { _ in observations.append("retrain"); return .completed }, emit: { observations.append($0) })
        #expect(first == .init(written: 0, keywords: .init(reindexed: 0, missing: 0), retrainOutcome: .noRetrainRan, documents: nil))
        #expect(observations.lines.filter { $0 == "reindex" }.count == 1)
        #expect(observations.lines.contains("  ↻ ssc facts: an earlier upgrade stopped before this step finished; the work it owed runs now"))
        #expect(!FileManager.default.fileExists(atPath: file.path))

        let second = try await SSCFactsConvergence.run(ledger: UpgradeCommand.sscDebtLedger(for: estate),
            payFacts: { _ in 0 }, reindexKeywords: { observations.append("reindex"); return nil },
            basisRetrainOwed: { false }, payRetrain: { _ in observations.append("retrain"); return .completed }, emit: { observations.append($0) })
        #expect(second == .init(written: 0, keywords: nil, retrainOutcome: .noRetrainRan, documents: nil))
        #expect(observations.lines.filter { $0 == "reindex" }.count == 1)
        #expect(!observations.lines.contains("retrain"))
        #expect(!FileManager.default.fileExists(atPath: file.path))
    }
}
