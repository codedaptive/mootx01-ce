import Foundation
import GeniusLocusKit
import LocusKit

// PalaceBridge.importPalaceWindow, the held part of importPalace: dedup snapshots through the last write.
// Over 150 lines: the knowledge_graph.sqlite3 store is one pass whose reads, anchor snapshot and
// captures interleave, so it stays whole beside the snapshots it guards against.
extension PalaceBridge {

    /// Snapshots the estate's dedup state, then writes the gathered chroma rows
    /// (`writeChromaRows`), the tunnels.json records and the knowledge_graph.sqlite3 entities
    /// and triples against it. Returns the report so far, the number of committed chroma
    /// rows, and the ids of every drawer the palace names that is live after the call (written,
    /// or present with unchanged content; tombstoned and refused rows are left out);
    /// `progress` fires every 10 committed chroma rows.
    ///
    /// The caller holds `EstateImportExclusion` for `handle.estateUUID` for the whole call;
    /// this function takes no lock, because the exclusion is not reentrant.
    func importPalaceWindow(
        palaceRoot: URL,
        into handle: EstateHandle,
        chromaRows: [(embeddingID: String, metadata: [String: String], isCloset: Bool)],
        tunnelRecords: [MemPalaceChromaAdapter.TunnelRecord],
        budget: MemPalaceImportBudget,
        now: Date,
        progress: VaultProgress?,
        mode: EncodeSpeed
    ) async throws -> (report: ImportReport, processed: Int, liveDrawerIDs: [String]) {
        let (existingLineageIDs, existingWings, existingContentByLineage, existingDrawerIDByLineage) =
            try await existingDrawerState(handle: handle, now: now)
        let existingSensitivityByLineage =
            try await existingSensitivityByLineage(handle: handle, now: now)
        // Exportability snapshot: compared against the would-be exportability
        // BEFORE the content-idempotent skip, so a public→private label change on
        // unchanged content is not silently suppressed. Ordered newest-first;
        // first-wins gives the most recently imported exportability per lineage.
        let existingExportabilityByLineage =
            try await existingExportabilityByLineage(handle: handle, now: now)
        let tombstonedLineageIDs =
            try await existingTombstonedLineageIDs(handle: handle, now: now)
        // Include tunnel source wings in the signature scan: tunnels created by
        // a prior import have sourceWing from the JSON, not from the drawer tree.
        let tunnelSourceWings = Set(tunnelRecords.map(\.source.wing))
        var existingTunnelSignatures = try await existingTunnelSignatures(
            handle: handle, wings: existingWings.union(tunnelSourceWings)
        )

        // Tunnel records are captured through GLK's handle-scoped verb below.

        // Declare the encode SPEED for this import's background drain before any
        // encode work is enqueued. SPEED only (foreground hard / background
        // gentle). Chroma rows always use captureBatch in ImportPolicy.bulkWindow
        // windows, with no size gate; typed-refused windows re-run as batches of one.
        await kit.setEncodeSpeed(mode, for: handle)

        var report = ImportReport()
        var processed = 0
        var liveDrawerIDs: [String] = []

        try await writeChromaRows(
            chromaRows,
            into: handle,
            existingLineageIDs: existingLineageIDs,
            existingSensitivityByLineage: existingSensitivityByLineage,
            tombstonedLineageIDs: tombstonedLineageIDs,
            existingContentByLineage: existingContentByLineage,
            existingExportabilityByLineage: existingExportabilityByLineage,
            existingDrawerIDByLineage: existingDrawerIDByLineage,
            now: now,
            progress: progress,
            report: &report,
            processed: &processed,
            liveDrawerIDs: &liveDrawerIDs
        )

        // --- Store 2: tunnels.json (preloaded by the caller for the snapshot) ---
        for record in tunnelRecords {
            try await importTunnelRecord(
                record,
                kit: kit,
                handle: handle,
                existingSignatures: &existingTunnelSignatures,
                now: now,
                report: &report
            )
        }

        // --- Store 3: knowledge_graph.sqlite3 ---
        let kgPath = palaceRoot
            .appendingPathComponent(MemPalaceChromaAdapter.knowledgeGraphRelativePath).path
        if FileManager.default.fileExists(atPath: kgPath) {
            let db = try SQLiteReadOnly(path: kgPath, budget: budget)

            // KG entities: each entity becomes a drawer in knowledge_graph/entities.
            for row in try db.query(
                "SELECT id, name, type, properties, created_at FROM entities ORDER BY id",
                context: "entities"
            ) {
                // An empty or NULL id has no identity to key a lineage on.
                guard let id = row[0], !id.isEmpty else { report.itemsSkipped += 1; continue }
                if let drawerID = try await importKGEntity(
                    id: id, name: row[1] ?? "",
                    createdAt: row[4],
                    handle: handle,
                    existingLineageIDs: existingLineageIDs,
                    existingSensitivityByLineage: existingSensitivityByLineage,
                    tombstonedLineageIDs: tombstonedLineageIDs,
                    existingContentByLineage: existingContentByLineage,
                    existingDrawerIDByLineage: existingDrawerIDByLineage,
                    now: now,
                    report: &report
                ) {
                    liveDrawerIDs.append(drawerID)
                }
            }

            let (postImportLineageIDs, _, _, _) = try await existingDrawerState(handle: handle, now: now)

            // Snapshot existing KG facts once before the triple loop, so the re-import
            // dedup guard runs without a per-fact probe. Each signature is built by
            // kgTripleSignature, the same function importKGTriple uses per triple.
            // Its anchor is the foreign palace key. This importer files that key in
            // `foreignSourceKey`, but rows written before that column existed carry it in
            // `sourceDrawerID`. `dedupAnchor(for:)` reads either, so a re-import recognises
            // both shapes. Reading only `foreignSourceKey` would duplicate every older row.
            // The same facts give the snapshot-only legacy set a no-key triple is also
            // looked up in by its id (`legacyKGSignatures`); nothing is added to it.
            let existingKGFacts = try await kit.recallKGFacts(handle)
            var existingKGSignatures: Set<[UInt8]> = Set(existingKGFacts.map {
                Array(Self.kgTripleSignature(
                    subject: $0.subject, predicate: $0.predicate, object: $0.object,
                    anchor: Self.dedupAnchor(for: $0)
                ).utf8)
            })
            let legacyKGSignatures = Self.legacyKGSignatures(existingKGFacts)

            // KG triples: each triple becomes a KGFact. Temporal validity
            // (valid_from, valid_to, confidence) is encoded as additional KGFacts
            // because KGFact has no stored temporal validity fields.
            for row in try db.query(
                """
                SELECT id, subject, predicate, object, valid_from, valid_to,
                       CAST(confidence AS TEXT), source_drawer_id
                FROM triples ORDER BY id
                """,
                context: "triples"
            ) {
                guard let id = row[0], !id.isEmpty else { report.itemsSkipped += 1; continue }
                try await importKGTriple(
                    id: id,
                    subject: row[1] ?? "",
                    predicate: row[2] ?? "",
                    object: row[3] ?? "",
                    validFrom: row[4],
                    validTo: row[5],
                    confidenceText: row[6],
                    sourceDrawerID: row[7] ?? "",
                    handle: handle,
                    existingLineageIDs: postImportLineageIDs,
                    tombstonedLineageIDs: tombstonedLineageIDs,
                    existingKGSignatures: &existingKGSignatures,
                    legacyKGSignatures: legacyKGSignatures,
                    now: now,
                    report: &report
                )
            }
        }
        return (report, processed, liveDrawerIDs)
    }
}
