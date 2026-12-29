import Foundation
import GeniusLocusKit

enum SSCFactsConvergence {
    static let step = "ssc-facts-backfill"
    static let factsPass = "facts-pass"
    static let keywordReindex = "keyword-reindex"
    static let basisRetrain = "basis-retrain"

    /// What a keyword reindex rebuilt: drawers reindexed, and indexed ids
    /// whose source row was missing.
    struct KeywordReindex: Equatable, Sendable {
        let reindexed: Int
        let missing: Int
    }

    /// One retrain report: the phase, the model ids, documents done of total.
    struct RetrainProgress: Sendable, Equatable {
        let phase: String
        let modelID: String
        let done: Int
        let total: Int
    }

    struct Outcome: Sendable, Equatable {
        let written: Int
        let keywords: KeywordReindex?
        let retrainOutcome: DutyRetrainOutcome
        let documents: Int?
    }

    static func run(
        ledger: any ConvergeDebtRecording,
        payFacts: (_ batch: @escaping @Sendable (_ paid: Int) -> Void) async throws -> Int,
        reindexKeywords: () async throws -> KeywordReindex?,
        basisRetrainOwed: () async throws -> Bool,
        payRetrain: (_ progress: @escaping @Sendable (RetrainProgress) -> Void) async throws -> DutyRetrainOutcome,
        emit: @escaping @Sendable (String) -> Void
    ) async throws -> Outcome {
        let owed: Set<String>
        do { owed = try ledger.owed(step) } catch {
            emit("  ⚠ ssc facts: the upgrade debt record could not be read (\(error)); treating the keyword reindex as owed")
            owed = [factsPass, keywordReindex]
        }
        if !owed.isEmpty {
            emit("  ↻ ssc facts: an earlier upgrade stopped before this step finished; the work it owed runs now")
        }
        try ledger.record(step, owes: owed.union([factsPass]))
        let paid = Tally()
        let written = try await payFacts { batch in
            emit("  … ssc facts: \(paid.add(batch)) drawer(s) written so far")
        }
        if owed.isEmpty && written == 0 {
            try ledger.clear(step)
            emit("  ✓ ssc facts: every drawer already carries its facts")
            return Outcome(written: 0, keywords: nil, retrainOutcome: .noRetrainRan, documents: nil)
        }
        var keywords: KeywordReindex?
        if !owed.isDisjoint(with: [keywordReindex, factsPass]) || written > 0 {
            try ledger.record(step, owes: owed.subtracting([factsPass]).union([keywordReindex]))
            keywords = try await rebuildKeywords(written: written, reindexKeywords: reindexKeywords, emit: emit)
        }
        let resumingRetrain = owed.contains(basisRetrain)
        let retrainOwed = resumingRetrain ? true : try await basisRetrainOwed()
        guard retrainOwed else {
            try ledger.clear(step)
            return Outcome(written: written, keywords: keywords, retrainOutcome: .noRetrainRan, documents: nil)
        }
        let (outcome, documents) = try await retrainBasis(
            ledger: ledger, resuming: resumingRetrain, payRetrain: payRetrain, emit: emit)
        return Outcome(written: written, keywords: keywords, retrainOutcome: outcome, documents: documents)
    }

    /// The keyword-only reindex and its two lines.
    private static func rebuildKeywords(
        written: Int, reindexKeywords: () async throws -> KeywordReindex?,
        emit: @Sendable (String) -> Void
    ) async throws -> KeywordReindex? {
        emit(written > 0
            ? "  … ssc facts: \(written) drawer(s) gained facts; rebuilding the keyword (BM25) documents of every indexed drawer; no vector is re-embedded"
            : "  … ssc facts: no drawer gained facts this run; rebuilding the keyword (BM25) documents of every indexed drawer, as the earlier upgrade owed; no vector is re-embedded")
        let report = try await reindexKeywords()
        guard let report else {
            emit("  ✓ ssc facts: \(written) drawer(s) written; this estate has no keyword index")
            return nil
        }
        emit("  ✓ ssc facts: \(written) drawer(s) written; keyword documents rebuilt for \(report.reindexed) drawer(s)"
            + (report.missing > 0 ? ", \(report.missing) indexed id(s) had no source" : ""))
        return report
    }

    private static func retrainBasis(
        ledger: any ConvergeDebtRecording, resuming: Bool,
        payRetrain: (_ progress: @escaping @Sendable (RetrainProgress) -> Void) async throws -> DutyRetrainOutcome,
        emit: @escaping @Sendable (String) -> Void
    ) async throws -> (DutyRetrainOutcome, Int?) {
        try ledger.record(step, owes: [basisRetrain])
        emit(resuming
            ? "  … ssc facts: resuming the basis retrain an earlier upgrade started"
            : "  … ssc facts: the corpus basis is owed a retrain (CorpusKit B-25); retraining it")
        let documents = Tally()
        let outcome = try await payRetrain { report in
            documents.set(report.total)
            emit("  … ssc facts retrain: \(report.phase) \(report.modelID) — \(report.done)/\(report.total)")
        }
        let total = documents.value
        switch outcome {
        case .completed:
            try ledger.clear(step)
            emit("  ✓ ssc facts: basis retrained" + (total.map { " over \($0) document(s)" } ?? ""))
        case .degraded:
            emit("  ⚠ ssc facts: \(BasisRetrainOutcome.degraded)")
        case .noRetrainRan:
            break
        }
        return (outcome, total)
    }

    /// A count the payments' `@Sendable` callbacks update.
    private final class Tally: @unchecked Sendable {
        private let lock = NSLock()
        private var current: Int?

        func add(_ amount: Int) -> Int {
            lock.withLock {
                let next = (current ?? 0) + amount
                current = next
                return next
            }
        }

        func set(_ amount: Int) { lock.withLock { current = amount } }

        var value: Int? { lock.withLock { current } }
    }
}
