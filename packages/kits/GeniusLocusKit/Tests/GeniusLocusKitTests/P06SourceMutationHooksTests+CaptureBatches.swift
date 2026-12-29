// P06SourceMutationHooksTests+CaptureBatches.swift
// P06SourceMutationHooksTests: capture batches agree with one-at-a-time capture and roll back whole (suite declared in P06SourceMutationHooksTests.swift).

import CorpusKit
@_spi(Testing) import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension P06SourceMutationHooksTests {
    // MARK: - Capture batches (WING-LEXICON-BATCH-FOLD-b, -c)

    /// A fresh estate (in-memory unless `storage` is given) with a corpus
    /// registered, so the wing-lexicon observer is installed on its source
    /// transactions.
    private func openBatchEstate(_ given: (any Storage)? = nil) async throws -> (GeniusLocusKit, EstateHandle, any Storage) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "batch-fold")
        let storage: any Storage = given
            ?? InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        try await kit.registerCorpus(corpus, for: handle)
        return (kit, handle, storage)
    }

    private func batchFrame(_ text: String, wing: String, lineage: UUID? = nil,
                            refused: Bool = false) -> CaptureFrame {
        // secret + exportable is the I-22 combination the write gate refuses.
        CaptureFrame(content: text, channel: .typed, room: "notes", latticeAnchor: .udc("100"),
            addedBy: "batch-fold", embeddingModelID: "deterministic",
            sensitivity: refused ? .secret : .normal, lineageID: lineage,
            exportability: refused ? .public_ : .private_, wing: wing)
    }

    private func allRows(_ storage: any Storage, _ table: String) async throws -> [StorageRow] {
        try await storage.rowStore.query(table: table, where: nil, orderBy: [], limit: nil, offset: nil)
    }

    private static func int(_ value: TypedValue?) -> Int64 {
        switch value { case .int(let n)?, .bitmap(let n)?: return n; default: return 0 }
    }

    private static func text(_ value: TypedValue?) -> String {
        if case .text(let t)? = value { return t }
        return ""
    }

    /// A re-import that supersedes N drawers of one wing: one counts-row
    /// decode, every predecessor superseded, one supersedes tunnel each.
    @Test func supersedingBatchDecodesTheWingCountsRowOnce() async throws {
        let (kit, handle, storage) = try await openBatchEstate()
        let lineages = (0..<12).map { _ in UUID() }
        let seeds = try await kit.captureBatch(handle, lineages.enumerated().map {
            batchFrame("first draft \($0.offset) on topic \($0.offset % 3)", wing: "First", lineage: $0.element) }, now: Self.captureNow)
        let probe = WingLexiconDecodeProbe()
        let successors = try await WingLexiconDecodeProbe.$current.withValue(probe) {
            try await kit.captureBatch(handle, lineages.enumerated().map {
                batchFrame("second draft \($0.offset) about subject \($0.offset % 4)", wing: "First", lineage: $0.element) }, now: Self.captureNow.addingTimeInterval(1))
        }
        #expect(probe.decodes == 1, "one counts-row decode for the supersede batch")
        let drawers = try await allRows(storage, "drawers")
        func state(_ id: String) -> Int64? {
            drawers.first { Self.text($0["id"]) == id }.map { Self.int($0["adjectiveBitmap"]) & 0x3f }
        }
        let tunnels = Set(try await allRows(storage, "tunnels").map { Self.text($0["id"]) })
        for (seed, next) in zip(seeds, successors) {
            #expect(state(seed.id) == Int64(State.superseded.rawValue))
            #expect(state(next.id) == Int64(State.active.rawValue))
            #expect(tunnels.contains("supersedes:\(next.id):\(seed.id)"))
        }
        // References follow the successors only.
        let refs = Set(try await allRows(storage, "corpus_provider_count_references").map { Self.text($0["content_id"]) })
        #expect(refs == Set(successors.map(\.id)))
    }

    /// What the equivalence compares, with every drawer id renamed to its
    /// write position (ids are random per estate; the counts blob's
    /// membership revision names the last folded source): per position the
    /// drawer's content, state and lineage position; the supersedes tunnels;
    /// each counts blob byte for byte with its document count; the
    /// references' revision and digest.
    private struct BatchSnapshot: Equatable {
        var drawers: [String]
        var tunnels: [String]
        var counts: [String]
        var references: [String]
        var audit: [String]
    }

    private func snapshot(_ storage: any Storage, order: [String]) async throws -> BatchSnapshot {
        let names = Dictionary(uniqueKeysWithValues: order.enumerated().map {
            ($0.element, String(format: "%036d", $0.offset)) })
        func rename(_ s: String) -> String { names.reduce(s) { $0.replacingOccurrences(of: $1.key, with: $1.value) } }
        let rows = try await allRows(storage, "drawers")
        let byID = Dictionary(uniqueKeysWithValues: rows.map { (Self.text($0["id"]), $0) })
        func lineagePosition(_ lineage: String) -> Int {
            order.firstIndex { Self.text(byID[$0]?["lineageID"]) == lineage } ?? -1
        }
        let drawers = order.map { id -> String in
            let row = byID[id]!
            return "\(Self.text(row["content"]))|\(Self.int(row["adjectiveBitmap"]) & 0x3f)|\(lineagePosition(Self.text(row["lineageID"])))"
        }
        let tunnels = try await allRows(storage, "tunnels").map {
            "\(rename(Self.text($0["id"])))|\(Self.text($0["sourceWing"]))/\(Self.text($0["sourceRoom"]))|"
                + "\(Self.text($0["targetWing"]))/\(Self.text($0["targetRoom"]))"
        }.sorted()
        let counts = try await allRows(storage, "corpus_provider_counts").map { row -> String in
            guard case .blob(let bytes)? = row["counts"] else { return "no blob" }
            return rename(String(decoding: bytes, as: UTF8.self)) + "|\(Self.int(row["doc_count"]))"
        }.sorted()
        let references = try await allRows(storage, "corpus_provider_count_references").map {
            "\(rename(Self.text($0["content_id"])))|\(Self.int($0["revision"]))|\(Self.text($0["digest"]))"
        }.sorted()
        // Every drawer's audit events in HLC order: (position, verb, reason).
        var events: [AuditEvent] = []
        for id in order { events += try await storage.auditLog.eventsForRow(UUID(uuidString: id)!) }
        let audit = events.sorted { $0.hlc < $1.hlc }.map {
            "\(rename($0.rowId.uuidString))|\($0.verb)|\($0.reason ?? "")"
        }
        return BatchSnapshot(drawers: drawers, tunnels: tunnels, counts: counts, references: references, audit: audit)
    }

    /// Batch == one at a time. The same seeds, then one mixed batch (fresh
    /// drawers into two wings, supersedes in both wings, two frames of one
    /// lineage) through `captureBatch`, against the same frames written one
    /// `capture` at a time in input order on a second estate. The mixed
    /// batch decodes each wing's counts row once.
    @Test func batchEqualsOneAtATime() async throws {
        let lineages = (0..<6).map { _ in UUID() }
        func wing(_ i: Int) -> String { i % 2 == 0 ? "First" : "Second" }
        let seedFrames = lineages.enumerated().map {
            batchFrame("seed \($0.offset) alpha beta topic \($0.offset % 3)", wing: wing($0.offset), lineage: $0.element) }
        let fresh = (0..<4).map { batchFrame("fresh \($0) gamma delta topic \($0 % 2)", wing: wing($0)) }
        // Every seed revised, then lineage 0 revised again later in the batch:
        // it must supersede the batch's own first revision.
        let superseding = lineages.enumerated().map {
            batchFrame("revised \($0.offset) epsilon topic \($0.offset % 2)", wing: wing($0.offset), lineage: $0.element) }
            + [batchFrame("revised again zeta topic", wing: wing(0), lineage: lineages[0])]
        // Fresh and superseding frames interleaved in the input.
        var mixed: [CaptureFrame] = []
        for i in 0..<max(fresh.count, superseding.count) {
            if i < superseding.count { mixed.append(superseding[i]) }
            if i < fresh.count { mixed.append(fresh[i]) }
        }

        let (batched, bh, batchStorage) = try await openBatchEstate()
        let batchSeeds = try await batched.captureBatch(bh, seedFrames, now: Self.captureNow)
        let probe = WingLexiconDecodeProbe()
        let out = try await WingLexiconDecodeProbe.$current.withValue(probe) {
            try await batched.captureBatch(bh, mixed, now: Self.captureNow.addingTimeInterval(1))
        }
        #expect(probe.decodes == 2, "a mixed batch decodes each of its two wings' counts row once")
        let batchOrder = (batchSeeds + out).map(\.id)

        let (single, sh, singleStorage) = try await openBatchEstate()
        var singleOrder = try await single.captureBatch(sh, seedFrames, now: Self.captureNow).map(\.id)
        for frame in mixed { singleOrder.append(try await single.capture(sh, frame, now: Self.captureNow.addingTimeInterval(TimeInterval(singleOrder.count + 1))).id) }

        let batch = try await snapshot(batchStorage, order: batchOrder)
        let reference = try await snapshot(singleStorage, order: singleOrder)
        #expect(batch.drawers == reference.drawers, "drawers")
        #expect(batch.tunnels == reference.tunnels, "supersedes tunnels")
        #expect(batch.counts == reference.counts, "counts blob bytes and document count")
        #expect(batch.references == reference.references, "references")
        #expect(batch.audit == reference.audit, "audit events in HLC order")
        // Audit and clock order equal input order: the batch's captures, in
        // HLC order, are positions 6... ascending.
        let captures = batch.audit.filter { $0.contains("|capture|") }.dropFirst(6).map { String($0.prefix(36)) }
        #expect(captures == (6..<batchOrder.count).map { String(format: "%036d", $0) }, "captures in input order")
        #expect(batch.audit.filter { $0.contains("|supersession cascade, lineageID ") }.count == 7,
            "one cascade flip per superseding drawer")
        // The last write (lineage 0 again) superseded the first input frame
        // (position 6, after the 6 seeds).
        #expect(batch.tunnels.contains { $0.hasPrefix("supersedes:" + String(format: "%036d", batchOrder.count - 1)
            + ":" + String(format: "%036d", 6) + "|") })
    }

    /// Two frames of a lineage the store has never seen, in one batch: the
    /// second supersedes the first (one active head, one tunnel), and the
    /// result equals writing the frames one `capture` at a time in input order.
    @Test func twoFramesOfANewLineageLeaveOneActiveHead() async throws {
        let lineage = UUID()
        let frames = [
            batchFrame("new lineage first draft alpha", wing: "First", lineage: lineage),
            batchFrame("unrelated fresh note beta", wing: "First"),
            batchFrame("new lineage second draft gamma", wing: "First", lineage: lineage),
        ]
        let (batched, bh, batchStorage) = try await openBatchEstate()
        let order = try await batched.captureBatch(bh, frames, now: Self.captureNow).map(\.id)
        let rows = try await allRows(batchStorage, "drawers")
        let heads = rows.filter { Self.text($0["lineageID"]) == lineage.uuidString
            && Self.int($0["adjectiveBitmap"]) & 0x3f == Int64(State.active.rawValue) }
        #expect(heads.map { Self.text($0["id"]) } == [order[2]], "one active head per lineage")

        let (single, sh, singleStorage) = try await openBatchEstate()
        var singleOrder: [String] = []
        for frame in frames { singleOrder.append(try await single.capture(sh, frame, now: Self.captureNow.addingTimeInterval(TimeInterval(singleOrder.count + 1))).id) }
        let batch = try await snapshot(batchStorage, order: order)
        #expect(batch == (try await snapshot(singleStorage, order: singleOrder)))
        #expect(batch.tunnels.contains("supersedes:" + String(format: "%036d", 2) + ":" + String(format: "%036d", 0)
            + "|First/notes|First/notes"))
    }

    /// All-or-nothing: a mixed batch (fresh drawers and supersedes in two
    /// wings) whose LAST drawer the write gate refuses (secret + exportable,
    /// I-22) leaves no drawer, no flip or tombstone, no tunnel, no audit
    /// event and no lexicon change, although every earlier drawer was already
    /// written inside the transaction. Covered with a refused superseding
    /// drawer last and with a refused fresh drawer last.
    private func expectMixedBatchIsAllOrNothing(_ storage: (any Storage)? = nil) async throws {
        let (kit, handle, storage) = try await openBatchEstate(storage)
        let lineages = (0..<4).map { _ in UUID() }
        func wing(_ i: Int) -> String { i % 2 == 0 ? "First" : "Second" }
        _ = try await kit.captureBatch(handle, lineages.enumerated().map {
            batchFrame("seed \($0.offset) alpha", wing: wing($0.offset), lineage: $0.element) }, now: Self.captureNow)
        func state() async throws -> String {
            let drawers = try await allRows(storage, "drawers").map {
                "\(Self.text($0["id"]))|\(Self.int($0["adjectiveBitmap"]))|\($0["tombstonedAt"].map { "\($0)" } ?? "nil")"
            }.sorted()
            let counts = try await allRows(storage, "corpus_provider_counts").map { "\($0["counts"].map { "\($0)" } ?? "")" }
            return "\(drawers)|\(try await allRows(storage, "tunnels").count)|"
                + "\(counts)|\(try await allRows(storage, "corpus_provider_count_references").count)|"
                + "\(try await storage.auditLog.count())"
        }
        func mixed(_ last: CaptureFrame) -> [CaptureFrame] {
            (0..<3).flatMap { i in
                [batchFrame("fresh \(i) beta", wing: wing(i)),
                 batchFrame("revised \(i) gamma", wing: wing(i), lineage: lineages[i])]
            } + [last]
        }
        let before = try await state()
        await #expect(throws: (any Error).self) {
            _ = try await kit.captureBatch(handle,
                mixed(self.batchFrame("revised refused", wing: "Second", lineage: lineages[3], refused: true)), now: Self.captureNow.addingTimeInterval(1))
        }
        #expect(try await state() == before, "refused superseding drawer last")
        await #expect(throws: (any Error).self) {
            _ = try await kit.captureBatch(handle, mixed(self.batchFrame("fresh refused", wing: "Second", refused: true)), now: Self.captureNow.addingTimeInterval(2))
        }
        #expect(try await state() == before, "refused fresh drawer last")
        let states = try await allRows(storage, "drawers").map { Self.int($0["adjectiveBitmap"]) & 0x3f }
        #expect(states.allSatisfy { $0 == Int64(State.active.rawValue) }, "no predecessor flipped")
    }

    @Test func aRefusedLastDrawerRollsBackAMixedBatchInMemory() async throws {
        try await expectMixedBatchIsAllOrNothing()
    }

    @Test func aRefusedLastDrawerRollsBackAMixedBatchOnSQLite() async throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("glk-batch-fold-sqlite-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite3"))))
        try await expectMixedBatchIsAllOrNothing(storage)
    }
}
