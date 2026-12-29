import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

/// The derived-signal tail of an import costs what the touched wings hold,
/// not what the estate holds, and never fails after the rows are written:
/// - the wing LSA cohort is one indexed wing read, not a walk of every
///   active drawer in the estate (rows read do not grow with other wings);
/// - the topic pass visits only the rooms of the touched wings (queries do
///   not grow with the rooms of other wings);
/// - a wing over the test's lowered lexicon budget is skipped and reported
///   owed, as the duty reports it, and the call still succeeds;
/// - a capture batch folds the wing lexicon with the same counts as one
///   capture at a time.
/// Twin of Rust `import_tail_cost_tests`.
@Suite("Import tail cost")
struct ImportTailCostTests {
    private let now = Date(timeIntervalSince1970: 1_790_000_100)

    private struct Env {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let storage: CountingStorage
    }

    private func env() async throws -> Env {
        let owner = OwnerCredentials(ownerIdentifier: "import-tail-cost")
        let storage = CountingStorage(InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        try await kit.registerCorpus(corpus, for: handle)
        return Env(kit: kit, handle: handle, storage: storage)
    }

    /// Capture `texts` into `wing`/`room` as one batch; the attached corpus
    /// reads its source records from the captured drawers.
    @discardableResult
    private func file(_ env: Env, wing: String, room: String, _ texts: [String]) async throws -> [String] {
        let frames = texts.map { CaptureFrame(content: $0, channel: .typed, room: room, latticeAnchor: .udc("100"),
            addedBy: "import-tail-cost", embeddingModelID: "deterministic", wing: wing) }
        let drawers = try await env.kit.captureBatch(env.handle, frames, now: now)
        return drawers.map(\.id)
    }

    private func wingID(_ env: Env, _ name: String) async throws -> String {
        let estate = try await env.kit.estate(for: env.handle)
        let root = try #require(try await estate.nodeStore.rootNode())
        let wing = try #require(try await estate.nodeStore.childNodes(parentId: root.id).first { $0.displayName == name })
        return wing.id.uuidString.lowercased()
    }

    private func texts(_ prefix: String, _ count: Int) -> [String] {
        (0..<count).map { "\(prefix) note \($0) about the harbour ferry timetable and tide \($0 % 5)" }
    }

    /// Rows read from `drawers` by one wing-LSA build of a three-source wing.
    private func lsaBuildRows(otherWingDrawers: Int) async throws -> Int {
        let env = try await env()
        try await file(env, wing: "small", room: "notes", texts("small", 3))
        try await file(env, wing: "large", room: "notes", texts("large", otherWingDrawers))
        let small = try await wingID(env, "small")
        let (report, reads) = try await env.storage.reads.measure {
            try await env.kit.rebuildWingLSA(env.handle, wingID: small, now: now)
        }
        #expect(report.requested == 3, "the cohort is the small wing's three sources")
        return reads.rows
    }

    @Test func wingLSACohortReadsItsOwnWingNotTheEstate() async throws {
        let besideTen = try await lsaBuildRows(otherWingDrawers: 10)
        let besideTwoHundred = try await lsaBuildRows(otherWingDrawers: 200)
        #expect(besideTen == besideTwoHundred,
            "drawer rows read for a three-source wing must not grow with another wing's size")
        #expect(besideTen <= 4 * 3, "four indexed reads of three rows at most; read \(besideTen)")
    }

    /// Queries of `drawers` made by the import tail for one touched wing while
    /// another, untouched wing holds `otherRooms` rooms.
    private func tailQueries(otherRooms: Int) async throws -> Int {
        let env = try await env()
        let touched = try await file(env, wing: "touched", room: "notes", texts("touched", 4))
        for room in 0..<otherRooms { try await file(env, wing: "untouched", room: "room-\(room)", texts("untouched", 3)) }
        let (report, reads) = try await env.storage.reads.measure {
            try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: touched, now: now)
        }
        #expect(report.touchedWings == [try await wingID(env, "touched")])
        return reads.calls
    }

    @Test func importTopicPassVisitsOnlyTheTouchedWingsRooms() async throws {
        // One versus two unrelated rooms detects even one extra drawer query per
        // unrelated room; more rooms add setup but no new equality boundary.
        let oneRoom = try await tailQueries(otherRooms: 1)
        let twoRooms = try await tailQueries(otherRooms: 2)
        #expect(oneRoom == twoRooms,
            "the tail's drawer queries must not grow with the rooms of a wing the import did not touch")
    }

    @Test func importTailReportsAnOverBudgetLexiconWingOwedAndSucceeds() async throws {
        let env = try await env()
        await env.kit.setWingLexiconBudgetForTests(8)
        // Nine sources exceed the test's lowered eight-source lexicon budget.
        let ids = try await file(env, wing: "archive", room: "ledger", (0..<9).map { "ledger entry term\($0) filed" })
        let report = try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: ids, lanes: ["lexicon"], now: now)
        let wing = try await wingID(env, "archive")
        #expect(!report.completed)
        #expect(report.touchedWings == [wing])
        #expect(report.lexiconWings.isEmpty)
        #expect(report.owedSignals.contains(.init(scopeID: wing, lane: "lexicon", reason: "budgetExceeded")))
    }

    /// An import tail builds at most `lexiconBuildLimit` wing lexicons and
    /// reports every other touched wing owed as `deferredToDrain`; the duty
    /// drain then pays each owed wing and leaves no debt.
    @Test func importTailDefersLexiconsPastItsLimitAndTheDrainPaysThem() async throws {
        let env = try await env()
        var ids: [String] = []
        for wing in 0..<6 { ids += try await file(env, wing: "wing-\(wing)", room: "notes", texts("w\(wing)", 4)) }
        let report = try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: ids,
            lanes: ["lexicon"], lexiconBuildLimit: 2, now: now)
        #expect(report.touchedWings.count == 6)
        #expect(report.lexiconWings.count == 2, "only the limit is built inline")
        let deferred = report.owedSignals.filter { $0.lane == "lexicon" && $0.reason == "deferredToDrain" }
        #expect(deferred.count == 4)
        #expect(!report.completed)
        #expect(Set(deferred.map(\.scopeID)).isDisjoint(with: report.lexiconWings))
        #expect(try await env.kit.dutyDebt(.wingLexicon, in: env.handle, now: now) == 4,
            "the census counts exactly the deferred wings")

        var paid = 0
        for _ in 0..<10 {
            _ = try await env.kit.enqueueDuty(.wingLexicon, in: env.handle, now: now)
            let drained = try await env.kit.drainDuty(.wingLexicon, in: env.handle, now: now)
            paid += drained.unitsPaid
            if drained.jobsRun == 0 || drained.remainingDebt == 0 { break }
        }
        #expect(paid == 4, "the drain builds every deferred wing")
        #expect(try await env.kit.dutyDebt(.wingLexicon, in: env.handle, now: now) == 0)
        for wing in report.touchedWings {
            let read = try await env.kit.queryWingLexicon(env.handle, wingID: wing, term: "note")
            #expect(read.readReceipt.availability == "available", "wing \(wing) has a published lexicon")
        }
    }

    /// Drawer rows read by an import tail over `wings` wings of four sources
    /// each, with the inline limit at 16.
    private func importTailRows(wings: Int) async throws -> (calls: Int, rows: Int, report: DerivedSignalRebuildReport, env: Env) {
        let env = try await env()
        var ids: [String] = []
        for wing in 0..<wings {
            ids += try await file(env, wing: "wing-\(String(format: "%02d", wing))", room: "notes", texts("w\(wing)", 4))
        }
        let (report, reads) = try await env.storage.reads.measure {
            try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: ids,
                lanes: ["lexicon"], lexiconBuildLimit: 16, now: now)
        }
        return (reads.calls, reads.rows, report, env)
    }

    /// An import touching more wings than the inline limit reads the drawers
    /// of the limit's wings only: the wings past it cost their sources' own
    /// rows (the id lookup that finds their wing) and their room's topic read,
    /// and no wing cohort read. The deferred wings are owed and the drain builds them.
    /// Twin of Rust `import_tail_reads_no_cohort_for_wings_past_its_limit`.
    @Test func importTailReadsNoCohortForWingsPastItsLimit() async throws {
        let sixteen = try await importTailRows(wings: 16)
        #expect(sixteen.report.lexiconWings.count == 16)
        #expect(sixteen.report.owedSignals.isEmpty)
        let twentyFour = try await importTailRows(wings: 24)
        #expect(twentyFour.report.lexiconWings.count == 16, "exactly the limit is built inline")
        #expect(twentyFour.report.owedSignals.filter { $0.reason == "deferredToDrain" }.count == 8)
        // Each deferred wing adds its room's own read (the topic pass, four
        // rows, one query) and nothing else: the sources are found by one
        // batched id lookup whose queries do not grow with the wing count,
        // and no wing cohort is read.
        #expect(twentyFour.calls - sixteen.calls == 8, "eight deferred wings add one room query each")
        #expect(twentyFour.rows - sixteen.rows == 8 * (4 + 4), "each adds its four sources and its room's four rows")
        let env = twentyFour.env
        #expect(try await env.kit.dutyDebt(.wingLexicon, in: env.handle, now: now) == 8)
        var paid = 0
        for _ in 0..<10 {
            _ = try await env.kit.enqueueDuty(.wingLexicon, in: env.handle, now: now)
            let drained = try await env.kit.drainDuty(.wingLexicon, in: env.handle, now: now)
            paid += drained.unitsPaid
            if drained.jobsRun == 0 || drained.remainingDebt == 0 { break }
        }
        #expect(paid == 8, "the drain builds every owed wing")
        #expect(try await env.kit.dutyDebt(.wingLexicon, in: env.handle, now: now) == 0)
    }

    /// An import tail rebuilds a wing whose lexicon was current before the
    /// import wrote into it, and never asks the currency test.
    @Test func importTailNeverReportsATouchedWingCurrent() async throws {
        let env = try await env()
        var ids: [String] = []
        for wing in 0..<3 { ids += try await file(env, wing: "wing-\(wing)", room: "notes", texts("w\(wing)", 4)) }
        _ = try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: ids, lanes: ["lexicon"], now: now)
        let again = try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: ids,
            lanes: ["lexicon"], lexiconBuildLimit: 16, now: now)
        #expect(again.currentLexiconWings.isEmpty)
        #expect(again.lexiconWings.count == 3)
    }

    /// With no limit (manual reindex) every touched wing is built inline.
    @Test func rebuildWithoutALimitBuildsEveryTouchedWing() async throws {
        let env = try await env()
        var ids: [String] = []
        for wing in 0..<4 { ids += try await file(env, wing: "wing-\(wing)", room: "notes", texts("w\(wing)", 4)) }
        let report = try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: ids, lanes: ["lexicon"], now: now)
        #expect(report.lexiconWings.count == 4 && report.completed)
    }

    /// A reindex over wings whose lexicons are all current builds none: every
    /// wing is reported current and none is owed.
    @Test func rebuildSkipsWingsWhoseLexiconIsCurrent() async throws {
        let env = try await env()
        var ids: [String] = []
        for wing in 0..<4 { ids += try await file(env, wing: "wing-\(wing)", room: "notes", texts("w\(wing)", 4)) }
        let first = try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: ids, lanes: ["lexicon"], now: now)
        #expect(first.lexiconWings.count == 4 && first.currentLexiconWings.isEmpty)

        let again = try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: ids,
            lanes: ["lexicon"], now: now)
        #expect(again.lexiconWings.isEmpty, "no lexicon is rebuilt")
        #expect(Set(again.currentLexiconWings) == Set(first.lexiconWings))
        #expect(again.completed && again.owedSignals.isEmpty, "current wings are not owed")
    }

    /// A wing whose membership changed since its lexicon was built is rebuilt;
    /// the wings beside it stay current.
    @Test func rebuildBuildsOnlyTheWingWhoseMembershipChanged() async throws {
        let env = try await env()
        var ids: [String] = []
        for wing in 0..<3 { ids += try await file(env, wing: "wing-\(wing)", room: "notes", texts("w\(wing)", 4)) }
        _ = try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: ids, lanes: ["lexicon"], now: now)

        ids += try await file(env, wing: "wing-1", room: "notes", ["w1 note extra about the harbour ferry"])
        let changed = try await wingID(env, "wing-1")
        let report = try await env.kit.rebuildDerivedSignals(handle: env.handle, sourceIDs: ids, lanes: ["lexicon"], now: now)
        #expect(report.lexiconWings == [changed])
        #expect(report.currentLexiconWings.count == 2 && !report.currentLexiconWings.contains(changed))
        #expect(report.completed)
    }

    @Test func captureBatchFoldsTheSameLexiconCountsAsSingleCaptures() async throws {
        let texts = texts("fold", 60)
        func counts(batched: Bool) async throws -> (NSDictionary?, Int, Int) {
            let env = try await env()
            if batched { try await file(env, wing: "fold", room: "notes", texts) }
            else { for text in texts { try await file(env, wing: "fold", room: "notes", [text]) } }
            let model = try WingLexiconStore.modelID(wingID: try await wingID(env, "fold"))
            let row = try #require(try await CorpusProviderCountsStore(storage: env.storage)
                .load(modelID: model, modelVersion: "wing-lexicon-current-v1"))
            let state = try JSONSerialization.jsonObject(with: row.counts) as? NSDictionary
            return (state?["pairs"] as? NSDictionary, row.documentCount, row.vocabSize)
        }
        let batched = try await counts(batched: true)
        let single = try await counts(batched: false)
        #expect(batched.1 == 60)
        #expect(batched.0 == single.0 && batched.1 == single.1 && batched.2 == single.2)
    }
}
