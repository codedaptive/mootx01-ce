// CorpusKitSync.swift
//
// Per-estate sync manifest for the standalone corpus's synced tables. Pairs
// with SynapseKit's vectors-table sync (when the application enables both):
// chunks and their vectors travel together in the same zone so they remain
// join-compatible across devices.
//
// CorpusKitSync.enable supplies this manifest and the guarded inbound storage
// through the engine's normal public initialization. No shipping standalone
// application composer invokes it; owned tests exercise the composition primitive.

import Foundation
import ConvergenceKit
import PersistenceKit

public enum CorpusKitSync {

    /// Build the SyncManifest for the standalone corpus in the given zone.
    ///
    /// Two synced tables, both bidirectional and `.appendOnly`:
    /// - `chunks`: content-addressed by `id` and written once. An expunge's
    ///   scrub (`BundleStore.scrubText`) is local to each device and is never
    ///   admitted as a remote update.
    /// - `corpus_erasures`: one immutable row per source/stamp fact, keyed by
    ///   `CorpusErasureStore.erasureUUID(for:stamp:)`. Every receiver folds its
    ///   source frontier and scrubs exactly the covered rows. Facts are never
    ///   tombstoned or retracted.
    ///
    /// `schemaVersion` is the synced shape's own version, independent of the
    /// store declarations: 2, since the synced schema gained `corpus_erasures`
    /// (Playground Rule 8).
    public static func manifest(zoneIdentifier: String) -> SyncManifest {
        SyncManifest(
            kitID: "CorpusKit",
            schemaVersion: 2,
            zoneIdentifier: zoneIdentifier,
            tables: [
                SyncedTable(
                    name: "chunks",
                    direction: .bidirectional,
                    primaryKeyColumn: "id",
                    conflictPolicy: .appendOnly
                ),
                SyncedTable(
                    name: CorpusErasureStore.tableName,
                    direction: .bidirectional,
                    primaryKeyColumn: "id",
                    conflictPolicy: .appendOnly,
                    allowsTombstones: false
                )
            ]
        )
    }

    public static func enable(
        engine: any SyncEngine, kind: CorpusSyncEngineKind,
        manifest: SyncManifest, storage: any Storage
    ) async throws {
        let state = try await CorpusSyncEngineStateStore.openForStorage(storage: storage)
        try await state.begin(kind)
        try CorpusSyncEngineBindings.set(kind, storage: storage, initialized: false, enabling: true)
        do {
            try await engine.enable(manifest: manifest, storage: inboundStorage(wrapping: storage))
        } catch {
            try CorpusSyncEngineBindings.set(kind, storage: storage, initialized: false, enabling: false)
            throw error
        }
        do {
            try await state.finalize(kind)
        } catch {
            let finalization = error
            try CorpusSyncEngineBindings.set(kind, storage: storage, initialized: false, enabling: false)
            do { try await engine.disable() }
            catch { throw CorpusSyncInitializationFailure.finalizationAndDisable(finalization, error) }
            throw finalization
        }
        try CorpusSyncEngineBindings.set(kind, storage: storage, initialized: true, enabling: false)
    }

    /// Pull through the public engine, then remove covered derived rows. Returns
    /// the exact engine receipt only after cleanup succeeds; either failure propagates.
    /// Cleanup deletes by item key and needs no timestamp or wall-clock read.
    public static func pull(engine: any SyncEngine, corpus: Corpus) async throws -> SyncReceipt {
        let receipt = try await engine.pull()
        try await corpus.reconcileErasureDerivedState()
        return receipt
    }

    /// The storage a sync engine is handed for a standalone corpus estate:
    /// `storage` wrapped in `CorpusInboundSyncStorage`, which applies
    /// CorpusKit's inbound rules (the refusal of a chunk or erasure row whose
    /// id is not a UUID in canonical form and of a chunk without a text
    /// source, chunk write-once, the erasure scrub, the refusal of a
    /// mis-keyed or unreadable erasure row, immutable fact insertion and folding
    /// with the chunk clock raised to the frontier, no erasure delete) to
    /// every sync-tagged write and forwards everything else unchanged.
    ///
    /// `enable` supplies this wrapper during normal engine initialization. No
    /// shipping application composes standalone sync; owned tests exercise it.
    public static func inboundStorage(wrapping storage: any Storage) -> CorpusInboundSyncStorage {
        CorpusInboundSyncStorage(wrapping: storage)
    }
}
