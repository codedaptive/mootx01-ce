// glk-scale-qual — the Swift shared-content scale-qualification driver.
//
// Executable driver for large-estate qualification runs, outside the swiftpm test harness.
//
//   MOOT_SCF_QUAL_DB=/path/to/clone.sqlite swift run -c release glk-scale-qual
//
// Point it ONLY at a RECOVERABLE CLONE of an estate — the migration
// rewrites the corpus lane in place. Prints `QUAL key=value` metric lines;
// resumable (kill and re-run to continue from the persisted record).

import CorpusKit
import CorpusKitWholeRecordDense
import CorpusKitProviders
import Foundation
import PersistenceKitSchemaMigrations
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

#if GLK_MIGRATION_V1_0_TO_V1_1

func q(_ label: String, _ value: Any) { print("QUAL \(label)=\(value)") }

guard let path = ProcessInfo.processInfo.environment["MOOT_SCF_QUAL_DB"] else {
    FileHandle.standardError.write(Data("MOOT_SCF_QUAL_DB not set — nothing to do\n".utf8))
    exit(2)
}
let ownerID = ProcessInfo.processInfo.environment["MOOT_SCF_QUAL_OWNER"] ?? "mootx01-user"
// A fixed instant (2025-07-20 UTC), passed as the explicit `now` of every open and
// migration call below, so the estate's stamps do not depend on when the run happens.
// The `Date()` reads in this file only time the phases.
let now = Date(timeIntervalSince1970: 1_753_000_000)

let storage = try SQLiteStorage(configuration: EstateConfiguration(
    estateID: UUID(),
    backend: .sqlite(url: URL(fileURLWithPath: path), busyTimeout: 30.0)))
let kit = GeniusLocusKit()
let owner = OwnerCredentials(ownerIdentifier: ownerID)
let tOpen = Date()
let handle = try await kit.open(
    storage: storage,
    owner: owner,
    identityKeyStore: InMemoryEstateIdentityKeyStore(),
    now: now)
q("open_secs", String(format: "%.2f", Date().timeIntervalSince(tOpen)))

let tMig = Date()
let report = try await kit.runSharedContentMigration(
    handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
let migSecs = Date().timeIntervalSince(tMig)
q("migration_secs", String(format: "%.2f", migSecs))
q("migration.state", report.state.rawValue)
q("migration.legacy_chunk_count", report.legacyChunkCount)
q("migration.legacy_vector_key_count", report.legacyVectorKeyCount)
q("migration.rebuilt_content_count", report.rebuiltContentCount)
q("migration.estimated_reclaimable_bytes", report.estimatedReclaimableBytes ?? -1)
if report.rebuiltContentCount > 0, migSecs > 0 {
    q("migration.index_throughput_per_sec",
      String(format: "%.1f", Double(report.rebuiltContentCount) / migSecs))
}

// Physical reclamation through the completion hook.
let tRec = Date()
let maintenance = try await kit.completeSharedContentReclaim(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
q("reclaim_secs", String(format: "%.2f", Date().timeIntervalSince(tRec)))
if let m = maintenance {
    q("reclaim.performed", m.performed)
    q("reclaim.freelist_before", m.freelistPagesBefore)
    q("reclaim.freelist_after", m.freelistPagesAfter)
    q("reclaim.file_bytes_before", m.fileSizeBytesBefore)
    q("reclaim.file_bytes_after", m.fileSizeBytesAfter)
    q("reclaim.wal_bytes_before", m.walBytesBefore)
    q("reclaim.wal_bytes_after", m.walBytesAfter)
    q("reclaim.reclaimed_bytes", m.reclaimedBytes)
}
let status = try await kit.sharedContentReclaimStatus(handle: handle)
q("status.state", status.state?.rawValue ?? "nil")
q("status.reclaimed_bytes", status.reclaimedBytes ?? -1)

// Post-migration recall qualification.
let contentSource = try await LocusDrawerCorpusContentSource(kit: kit, handle: handle)
let engine = try await CorpusContentEngine(
    storage: storage,
    configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
    source: contentSource,
    models: CorpusEnsemble.defaultEnsemble())
let tokenStream = try await tokenStreamFingerprint(source: contentSource)
q("recall.token_stream_fnv64", tokenStream.digest)
q("recall.token_count", tokenStream.tokenCount)
q("recall.indexed_sources", try await engine.count())
q("recall.coverage_attestations", try await engine.indexCoverageAttestations().count)
for generation in await engine.providerGenerations() {
    q("recall.coverage.\(generation.modelID)",
      try await engine.coveredCount(modelID: generation.modelID) ?? 0)
    // Full digest, not a display prefix: a short prefix can conceal a real large-corpus trainer divergence.
    q("recall.generation.\(generation.modelID)", generation.basisDigest)
}
let queries = ["project planning decisions",
               "release engineering process",
               "memory estate"]
for (i, query) in queries.enumerated() {
    // Whole-record float lane probe.
    let tF = Date()
    let perSignal = await engine.floatNearestPerSignal(query: query, limit: 5)
    q("recall.q\(i).float_all_signals_ms",
      String(format: "%.1f", Date().timeIntervalSince(tF) * 1000))
    for (modelID, outcome) in perSignal {
        if case .hits(let hitsList) = outcome {
            q("recall.q\(i).float.\(modelID).served", !hitsList.isEmpty)
        } else {
            q("recall.q\(i).float.\(modelID).served", false)
        }
    }
    let tQ = Date()
    let hits = try await engine.bm25TopK(query: query, limit: 5)
    q("recall.q\(i).latency_ms",
      String(format: "%.1f", Date().timeIntervalSince(tQ) * 1000))
    q("recall.q\(i).hits", hits.count)
    if let top = hits.first {
        let hydrated = (try? await kit.getDrawers(
            in: handle, ids: [top.id], hydrationLevel: .full
        ).first) != nil
        q("recall.q\(i).top_score", String(format: "%.3f", top.score))
        q("recall.q\(i).top_hydrates_directly", hydrated)
    }
}
try await kit.close(handle)
q("done", true)

#else
FileHandle.standardError.write(Data(
    "glk-scale-qual requires --traits MigrationFloor1_0\n".utf8))
exit(2)
#endif
