import Foundation
import GeniusLocusKit
import Testing
@testable import mootx01

enum FactsFailure: Error, Equatable, Sendable, CustomStringConvertible {
    case read, record, facts, reindex, retrain
    var description: String { self == .read ? "read failure" : "failure" }
}

private final class FactsRecorder: ConvergeDebtRecording, @unchecked Sendable {
    private let lock = NSLock()
    private var debt: Set<String>
    private var entries: [String] = []
    var failRead = false
    var failRecord = false
    init(_ initial: Set<String> = []) { debt = initial }
    func owed(_ step: String) throws -> Set<String> {
        try lock.withLock { entries.append("owed \(step)"); if failRead { throw FactsFailure.read }; return debt }
    }
    func record(_ step: String, owes: Set<String>) throws {
        try lock.withLock {
            entries.append("record \(step) \(owes.sorted().joined(separator: ","))")
            if failRecord { throw FactsFailure.record }
            debt = owes
        }
    }
    func clear(_ step: String) throws { lock.withLock { entries.append("clear \(step)"); debt = [] } }
    func add(_ line: String) { lock.withLock { entries.append(line) } }
    var log: [String] { lock.withLock { entries } }
    var remaining: Set<String> { lock.withLock { debt } }
}

@Suite("SSC facts convergence")
struct SSCFactsConvergenceTests {
    @Test func ledgerItemNames() {
        #expect(SSCFactsConvergence.factsPass == "facts-pass")
        #expect(SSCFactsConvergence.keywordReindex == "keyword-reindex")
        #expect(SSCFactsConvergence.basisRetrain == "basis-retrain")
    }

    @Test func nothingOwedAndNoWrites() async throws {
        let fake = FactsRecorder()
        let result = try await SSCFactsConvergence.run(ledger: fake, payFacts: { _ in fake.add("facts"); return 0 },
            reindexKeywords: { fake.add("reindex"); return nil }, basisRetrainOwed: { fake.add("gate"); return true },
            payRetrain: { _ in fake.add("retrain"); return .completed }, emit: { fake.add($0) })
        #expect(result == .init(written: 0, keywords: nil, retrainOutcome: .noRetrainRan, documents: nil))
        #expect(fake.log == ["owed ssc-facts-backfill", "record ssc-facts-backfill facts-pass", "facts",
            "clear ssc-facts-backfill", "  ✓ ssc facts: every drawer already carries its facts"])
    }

    @Test func writtenFactsReindexWithoutRetrainWhenGateFalse() async throws {
        let fake = FactsRecorder()
        let result = try await SSCFactsConvergence.run(ledger: fake, payFacts: { batch in batch(2); batch(1); return 3 },
            reindexKeywords: { fake.add("reindex"); return .init(reindexed: 7, missing: 0) },
            basisRetrainOwed: { fake.add("gate"); return false }, payRetrain: { _ in fake.add("retrain"); return .completed },
            emit: { fake.add($0) })
        #expect(result == .init(written: 3, keywords: .init(reindexed: 7, missing: 0), retrainOutcome: .noRetrainRan, documents: nil))
        #expect(fake.log == ["owed ssc-facts-backfill", "record ssc-facts-backfill facts-pass",
            "  … ssc facts: 2 drawer(s) written so far", "  … ssc facts: 3 drawer(s) written so far",
            "record ssc-facts-backfill keyword-reindex",
            "  … ssc facts: 3 drawer(s) gained facts; rebuilding the keyword (BM25) documents of every indexed drawer; no vector is re-embedded",
            "reindex", "  ✓ ssc facts: 3 drawer(s) written; keyword documents rebuilt for 7 drawer(s)",
            "gate", "clear ssc-facts-backfill"])
    }

    @Test func writtenFactsReindexAndRetrainWhenGateTrue() async throws {
        let fake = FactsRecorder()
        let result = try await SSCFactsConvergence.run(ledger: fake, payFacts: { _ in 3 },
            reindexKeywords: { fake.add("reindex"); return .init(reindexed: 7, missing: 0) },
            basisRetrainOwed: { fake.add("gate"); return true }, payRetrain: { progress in
                fake.add("retrain")
                progress(.init(phase: "training", modelID: "lsa-v1", done: 0, total: 10))
                progress(.init(phase: "publishing", modelID: "lsa-v1", done: 11, total: 11))
                return .completed
            }, emit: { fake.add($0) })
        #expect(result == .init(written: 3, keywords: .init(reindexed: 7, missing: 0), retrainOutcome: .completed, documents: 11))
        #expect(fake.log == ["owed ssc-facts-backfill", "record ssc-facts-backfill facts-pass",
            "record ssc-facts-backfill keyword-reindex",
            "  … ssc facts: 3 drawer(s) gained facts; rebuilding the keyword (BM25) documents of every indexed drawer; no vector is re-embedded",
            "reindex", "  ✓ ssc facts: 3 drawer(s) written; keyword documents rebuilt for 7 drawer(s)",
            "gate", "record ssc-facts-backfill basis-retrain",
            "  … ssc facts: the corpus basis is owed a retrain (CorpusKit B-25); retraining it", "retrain",
            "  … ssc facts retrain: training lsa-v1 — 0/10", "  … ssc facts retrain: publishing lsa-v1 — 11/11",
            "clear ssc-facts-backfill", "  ✓ ssc facts: basis retrained over 11 document(s)"])
    }

    @Test func resumesKeywordReindexWithoutWrites() async throws {
        let fake = FactsRecorder(["keyword-reindex"])
        let result = try await SSCFactsConvergence.run(ledger: fake, payFacts: { _ in 0 },
            reindexKeywords: { fake.add("reindex"); return .init(reindexed: 4, missing: 0) },
            basisRetrainOwed: { fake.add("gate"); return false }, payRetrain: { _ in fake.add("retrain"); return .completed }, emit: { fake.add($0) })
        #expect(result == .init(written: 0, keywords: .init(reindexed: 4, missing: 0), retrainOutcome: .noRetrainRan, documents: nil))
        #expect(fake.log == ["owed ssc-facts-backfill",
            "  ↻ ssc facts: an earlier upgrade stopped before this step finished; the work it owed runs now",
            "record ssc-facts-backfill facts-pass,keyword-reindex", "record ssc-facts-backfill keyword-reindex",
            "  … ssc facts: no drawer gained facts this run; rebuilding the keyword (BM25) documents of every indexed drawer, as the earlier upgrade owed; no vector is re-embedded",
            "reindex", "  ✓ ssc facts: 0 drawer(s) written; keyword documents rebuilt for 4 drawer(s)",
            "gate", "clear ssc-facts-backfill"])
    }

    static let retrainCases: [(DutyRetrainOutcome, Set<String>, [String])] = [
        (.completed, [], ["clear ssc-facts-backfill", "  ✓ ssc facts: basis retrained"]),
        (.degraded, ["basis-retrain"], ["  ⚠ ssc facts: basis retrain degraded — a backstop was reached; the serving basis is kept and the retrain is still owed"]),
        (.noRetrainRan, ["basis-retrain"], []),
    ]

    @Test(arguments: retrainCases)
    func resumedRetrainDebt(outcome: DutyRetrainOutcome, remaining: Set<String>, lines: [String]) async throws {
        let fake = FactsRecorder(["basis-retrain"])
        let result = try await SSCFactsConvergence.run(ledger: fake, payFacts: { _ in 0 },
            reindexKeywords: { fake.add("reindex"); return nil }, basisRetrainOwed: { fake.add("gate"); return false },
            payRetrain: { _ in fake.add("retrain"); return outcome }, emit: { fake.add($0) })
        #expect(result == .init(written: 0, keywords: nil, retrainOutcome: outcome, documents: nil))
        #expect(fake.remaining == remaining)
        #expect(fake.log == ["owed ssc-facts-backfill",
            "  ↻ ssc facts: an earlier upgrade stopped before this step finished; the work it owed runs now",
            "record ssc-facts-backfill basis-retrain,facts-pass", "record ssc-facts-backfill basis-retrain",
            "  … ssc facts: resuming the basis retrain an earlier upgrade started", "retrain"] + lines)
    }

    @Test(arguments: [FactsFailure.facts, .reindex, .retrain])
    func interruptionLeavesDebtAndNextRunPaysIt(_ failure: FactsFailure) async throws {
        let fake = FactsRecorder()
        await #expect(throws: failure) {
            try await SSCFactsConvergence.run(ledger: fake, payFacts: { _ in
                if failure == .facts { throw failure }; return 3
            }, reindexKeywords: {
                fake.add("reindex first"); if failure == .reindex { throw failure }; return .init(reindexed: 3, missing: 0)
            }, basisRetrainOwed: { true }, payRetrain: { _ in throw failure }, emit: { fake.add($0) })
        }
        #expect(fake.remaining == (failure == .facts ? ["facts-pass"] : failure == .reindex ? ["keyword-reindex"] : ["basis-retrain"]))
        let result = try await SSCFactsConvergence.run(ledger: fake, payFacts: { _ in 0 },
            reindexKeywords: { fake.add("reindex resumed"); return .init(reindexed: 3, missing: 0) },
            basisRetrainOwed: { fake.add("gate resumed"); return false },
            payRetrain: { _ in fake.add("retrain resumed"); return .completed }, emit: { fake.add($0) })
        #expect(fake.remaining.isEmpty)
        #expect(result.retrainOutcome == (failure == .retrain ? .completed : .noRetrainRan))
        #expect(fake.log.contains(failure == .retrain ? "retrain resumed" : "reindex resumed"))
        if failure == .retrain { #expect(!fake.log.contains("gate resumed")); #expect(!fake.log.contains("reindex resumed")) }
    }

    @Test func unreadableDebtConservativelyReindexes() async throws {
        let fake = FactsRecorder(); fake.failRead = true
        let result = try await SSCFactsConvergence.run(ledger: fake, payFacts: { _ in 0 },
            reindexKeywords: { fake.add("reindex"); return .init(reindexed: 2, missing: 0) },
            basisRetrainOwed: { fake.add("gate"); return false }, payRetrain: { _ in fake.add("retrain"); return .completed }, emit: { fake.add($0) })
        #expect(result == .init(written: 0, keywords: .init(reindexed: 2, missing: 0), retrainOutcome: .noRetrainRan, documents: nil))
        #expect(fake.log == ["owed ssc-facts-backfill",
            "  ⚠ ssc facts: the upgrade debt record could not be read (read failure); treating the keyword reindex as owed",
            "  ↻ ssc facts: an earlier upgrade stopped before this step finished; the work it owed runs now",
            "record ssc-facts-backfill facts-pass,keyword-reindex", "record ssc-facts-backfill keyword-reindex",
            "  … ssc facts: no drawer gained facts this run; rebuilding the keyword (BM25) documents of every indexed drawer, as the earlier upgrade owed; no vector is re-embedded",
            "reindex", "  ✓ ssc facts: 0 drawer(s) written; keyword documents rebuilt for 2 drawer(s)", "gate", "clear ssc-facts-backfill"])
    }

    @Test(arguments: [false, true])
    func keywordReportLines(missing: Bool) async throws {
        let fake = FactsRecorder()
        let result = try await SSCFactsConvergence.run(ledger: fake, payFacts: { _ in 3 },
            reindexKeywords: { missing ? .init(reindexed: 2, missing: 1) : nil },
            basisRetrainOwed: { false }, payRetrain: { _ in fake.add("retrain"); return .completed }, emit: { fake.add($0) })
        #expect(result.keywords == (missing ? .init(reindexed: 2, missing: 1) : nil))
        #expect(fake.log == ["owed ssc-facts-backfill", "record ssc-facts-backfill facts-pass", "record ssc-facts-backfill keyword-reindex",
            "  … ssc facts: 3 drawer(s) gained facts; rebuilding the keyword (BM25) documents of every indexed drawer; no vector is re-embedded",
            missing ? "  ✓ ssc facts: 3 drawer(s) written; keyword documents rebuilt for 2 drawer(s), 1 indexed id(s) had no source" : "  ✓ ssc facts: 3 drawer(s) written; this estate has no keyword index",
            "clear ssc-facts-backfill"])
    }

    @Test func recordingFailurePreventsWork() async {
        let fake = FactsRecorder(); fake.failRecord = true
        await #expect(throws: FactsFailure.record) {
            try await SSCFactsConvergence.run(ledger: fake, payFacts: { _ in fake.add("facts"); return 0 },
                reindexKeywords: { fake.add("reindex"); return nil }, basisRetrainOwed: { fake.add("gate"); return false },
                payRetrain: { _ in fake.add("retrain"); return .completed }, emit: { fake.add($0) })
        }
        #expect(fake.log == ["owed ssc-facts-backfill", "record ssc-facts-backfill facts-pass"])
    }
}
