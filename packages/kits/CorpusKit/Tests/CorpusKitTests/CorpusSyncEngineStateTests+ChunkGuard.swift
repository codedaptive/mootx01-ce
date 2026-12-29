import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import SynapseKit
import Testing

import CorpusKit

extension CorpusSyncEngineStateTests {
    // MARK: Chunk writes gated on the resolved lifecycle

    /// The inbound chunk write resolves the estate's lifecycle inside its own transaction,
    /// after the id form and before the held-key shortcut, the source check and the write.
    /// An estate with unresolved lifecycle (durable intent, an unreadable row, or initialized
    /// but not enabled on this instance) refuses every chunk write operationally, and a
    /// malformed or missing id is refused first as a constraint. No engine record, or a
    /// completed binding on this instance, admits new rows and no-ops held keys. A normal
    /// public enable clears the intent and unbound cases, not the unreadable-row case.
    /// These are direct inbound-seam calls, not sync-transport delivery.
    @Test(arguments: ChunkGuardLifecycle.allCases)
    func guardedChunkRequiresResolvedLifecycle(_ lifecycle: ChunkGuardLifecycle) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let fixture = try await chunkGuardFixture(lifecycle)
            if lifecycle.admitsWrites {
                try await expectAdmittedChunkWrites(fixture)
                return
            }
            try await expectRefusedChunkWrites(fixture)
            guard lifecycle.clearsOnEnable else { return }
            try await CorpusKitSync.enable(engine: FederationSyncEngine(), kind: .federation,
                                           manifest: CorpusKitSync.manifest(zoneIdentifier: "chunk-guard"),
                                           storage: fixture.spy)
            try await expectAdmittedChunkWrites(fixture)
        }
    }

    /// The lifecycle refusal is `StorageError.backendUnavailable` (S-295 item 2): under
    /// durable intent, initialized-but-unbound and an unreadable row, a new chunk row sent
    /// through the inbound seam's `insertSync` and `upsertSync` throws exactly that error,
    /// and no chunk row for the sent id is stored.
    /// Rust twin: lifecycle_refusal_is_backend_unavailable.
    @Test(arguments: [ChunkGuardLifecycle.intentUnresolved, .initializedUnbound, .unreadableRow])
    func lifecycleRefusalIsBackendUnavailable(_ lifecycle: ChunkGuardLifecycle) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let fixture = try await chunkGuardFixture(lifecycle)
            let seam = CorpusKitSync.inboundStorage(wrapping: fixture.spy)
            let newRow = fixture.newRow
            let sentID = try #require(newRow["id"])

            let inserted = await thrownError {
                _ = try await seam.rowStore.insertSync(table: "chunks", values: newRow)
            }
            let upserted = await thrownError {
                _ = try await seam.rowStore.upsertSync(table: "chunks", values: newRow, conflictColumns: ["id"])
            }

            #expect(isOperationalRefusal(inserted),
                    "insertSync under \(lifecycle.rawValue) did not throw backendUnavailable: \(String(describing: inserted))")
            #expect(isOperationalRefusal(upserted),
                    "upsertSync under \(lifecycle.rawValue) did not throw backendUnavailable: \(String(describing: upserted))")
            let stored = try await fixture.device.storage.rowStore.query(
                table: "chunks",
                where: .eq(Column(table: "chunks", name: "id"), sentID),
                orderBy: [], limit: nil, offset: nil)
            #expect(stored.isEmpty, "a refused chunk row was stored under \(lifecycle.rawValue)")
        }
    }
}
