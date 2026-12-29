// UpgradeCommandSourceTests+VectorMaintenance.swift
//
// Vector-tier maintenance: VACUUM reporting, the vector schema open, the span
// backfill and the vector reclaim.
// Part of the UpgradeCommandSourceTests suite (described in UpgradeCommandSourceTests.swift).

import Foundation
import Testing

extension UpgradeCommandSourceTests {

    @Test("VACUUM failure after inventory trim reports the failure truthfully, not 'estate is unaffected'")
    func vacuumFailureMessageIsAccurate() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        // The typed catch must exist — discriminates VACUUM failure (estate IS
        // affected, trim committed) from pre-trim errors (estate unchanged).
        #expect(source.contains("catch let err as StorageMaintenanceError"))
        // The accurate message names VACUUM as the failure site and confirms
        // the trim completed so the operator knows what happened.
        #expect(source.contains("VACUUM failed"))
        #expect(source.contains("The inventory trim completed (legacy vector keys cleared)"))
        #expect(source.contains("Freed pages are on the freelist"))
    }

    @Test("every fresh maintenance storage opens the vector schema before the reclaim and the span backfill use it")
    func freshMaintenanceStoragesOpenTheVectorSchema() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        // A fresh SQLiteStorage carries no table declarations; the row store
        // derives the primary key of a delete from the declared table, so the
        // vector schema must be opened before the first use of each fresh
        // connection. The open must precede the use in source order.
        let backfillOpen = try #require(
            source.range(of: "try await backfillStorage.open(schema: VectorStore.schemaDeclaration)"))
        let backfillUse = try #require(
            source.range(of: "SpanEncodeBackfill.run(\n                    storage: backfillStorage"))
        #expect(backfillOpen.upperBound <= backfillUse.lowerBound,
                "the span backfill storage is opened with the vector schema before SpanEncodeBackfill.run")
        let reclaimOpen = try #require(
            source.range(of: "try await reclaimStorage.open(schema: VectorStore.schemaDeclaration)"))
        let reclaimUse = try #require(
            source.range(of: "reclaimVectorRows(storage: reclaimStorage"))
        #expect(reclaimOpen.upperBound <= reclaimUse.lowerBound,
                "the reclaim storage is opened with the vector schema before reclaimVectorRows is called on it")
    }

    @Test("runSpanEncodeBackfill provisions the default encoder before wiring — migration writes the activation key")
    func spanEncodeProvisionsTheDefaultEncoder() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        let funcStart = try #require(source.range(of: "private func runSpanEncodeBackfill")?.lowerBound)
        let funcEnd = try #require(source.range(of: "static let retiredDenseFamilyModelIDs", range: funcStart..<source.endIndex)?.lowerBound)
        let body = source[funcStart..<funcEnd]
        let provisionAt = try #require(body.range(of: "kit.provisionDefaultEncoderIfAbsent(for: handle)")?.lowerBound)
        let wireAt = try #require(body.range(of: "kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)")?.lowerBound)
        #expect(provisionAt < wireAt, "the key is written before the wire so the same open activates the encoder")
    }

    @Test("span backfill repairs indexed legacy versions and writes the canonical shared version")
    func spanBackfillRepairsLegacyContentVersions() throws {
        let sourceURL = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Sources/mootx01/Commands/SpanEncodeBackfill.swift")
        let source = try String(contentsOf: sourceURL, encoding: .utf8)
        #expect(source.contains("activeDrawersAfterStrict(id: repairCursor, limit: repairPageSize)"))
        #expect(source.contains("strictSpanVectorSnapshot("))
        #expect(source.contains("SpanContentVersion.requiresRepair("))
        #expect(source.contains("SpanContentVersion.fnv1a64(drawer.content)"))
        #expect(!source.contains("columns: [\"content_hash\"]"))
    }

    @Test("runSpanEncodeBackfill and runVectorReclaim open through the migration catalog before touching the vector tier")
    func spanEncodeAndReclaimRunTheCatalogFirst() throws {
        let source = try String(contentsOf: Self.commandSourceURL, encoding: .utf8)
        for (name, end) in [
            ("private func runSpanEncodeBackfill", "static let retiredDenseFamilyModelIDs"),
            ("private func runVectorReclaim", "private func runSharedContentReclaimIfPending"),
        ] {
            let funcStart = try #require(source.range(of: name)?.lowerBound)
            let funcEnd = try #require(source.range(of: end, range: funcStart..<source.endIndex)?.lowerBound)
            let body = source[funcStart..<funcEnd]
            let catalogAt = try #require(body.range(of: "GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)")?.lowerBound)
            let vectorAt = try #require(
                body.range(of: name.hasSuffix("Backfill") ? "SpanEncodeBackfill.run(" : "reclaimVectorRows(storage: reclaimStorage")?.lowerBound)
            #expect(catalogAt < vectorAt, "\(name): the catalog must run before the vector tier is touched")
        }
        #expect(source.contains("static let retiredDenseFamilyModelIDs = [\"nmf-v1\", \"ppmi-v1\", \"fdc-v1\"]"))
    }
}
