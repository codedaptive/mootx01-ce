import CorpusKit
import EideticLib
import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {
    /// Wire the engine's `onEncoded` callback — the encode rider — to (1) roll
    /// up the touched LocusKit rooms, (2) append the A2 encode-completion
    /// marker, and (3) write each encoded drawer's structural fingerprint lane
    /// entry (`writeStructuralFingerprint`).
    ///
    /// CorpusKit owns the encode pipeline and fires this callback with the
    /// encoded drawer ids, the drain unit's queue session id and the unit's
    /// encode-end instant (read once from the engine's drain clock after the
    /// batch commits). The rider stamps the marker, the fingerprint lane
    /// entries and the centroid fold from that instant. The callback fires
    /// while the batch's jobs are STILL IN-FLIGHT (the
    /// engine replies after the callback returns), so the rider's work
    /// participates in drain-completion accounting: after `awaitEncodeDrain`
    /// returns, every captured drawer that rode the encode stream is
    /// BM25/vector searchable, rolled up, and present in the fingerprint lane.
    /// GLK never performs the encode itself. Every step is best-effort: the
    /// drawer rows and the corpus index are durable, and a failed rider step
    /// is repeated on the drawer's next encode.
    ///
    /// Called from `wireSubstores` (for `.glk`/`.corpusOnly` estates) on both
    /// the provision and serve-open paths, BEFORE `mountIngestQueue`: the mount
    /// starts the drain worker on the persisted queue, and a serve-open resumed
    /// backlog must find this rider already installed or its batches encode
    /// without the rider's work. The closure captures the GLK actor AND the
    /// engine weakly: it is stored on the engine, so a strong engine capture
    /// would make the engine own itself and outlive every kit reference, its
    /// drain worker with it. The closure runs inside the engine's own drain
    /// pass, so the engine resolves whenever it matters.
    internal func wireCorpusRoomRollup(_ corpus: CorpusContentEngine, for handle: EstateHandle) async {
        if roomRollupsLanded[handle] == nil { roomRollupsLanded[handle] = 0 }
        if let estate = try? estate(for: handle), (try? await rootRebuildMetaPending(estate)) == true {
            rootRebuildsOwed.insert(handle)
        }
        await corpus.setOnEncoded { [weak self, weak corpus] drawerIDs, unitSessionID, encodeCompletedAt in
            guard let self, let corpus else { return }
            // `encodeCompletedAt` is the drain's post-commit clock reading,
            // taken before the rollup and the fingerprint writes, so the A2
            // marker anchors on encode-end (the C3 INGEST derivation depends
            // on this alignment).
            guard let estate = try? await self.estate(for: handle) else { return }
            await self.rollupRoomsCoalesced(handle, estate: estate, drawerIDs: drawerIDs, corpus: corpus)
            // A2 encode-completion audit marker: exactly one per drain unit,
            // anchored on the unit's first drawer, carrying the queue session
            // id and row count in the reason column. Flag-gated ON by default
            // (MOOTX01_ENCODE_MARKERS=off disables); "markers present" is a
            // provenance input to the artifact build (B2). Best-effort like
            // the rollup above — but a swallowed failure is still LOGGED:
            // silent forever-failure would make artifacts unmeasurable with
            // no operator signal (the B7 hard-fail depends on markers existing).
            if Self.encodeMarkersEnabled, let firstID = drawerIDs.first {
                do {
                    try await estate.appendEncodeCompleteMarker(
                        firstDrawerID: firstID,
                        rowCount: drawerIDs.count,
                        unitSessionID: unitSessionID,
                        at: encodeCompletedAt
                    )
                } catch {
                    GLKLog.kit.warning("encode-completion marker failed for unit \(unitSessionID, privacy: .public): \(error, privacy: .public)")
                }
            }
            // Structural fingerprint lane: one `distillation-features-v1`
            // entry per encoded drawer, so the drawer is reachable by the
            // fingerprint recall lane and by consolidation's cluster detection
            // from the moment it is searchable in the corpus. The lane entry
            // is stamped with the encode-end instant the callback delivers,
            // the same instant the marker above carries.
            var laneDrawers: [(id: String, content: String)] = []
            laneDrawers.reserveCapacity(drawerIDs.count)
            for drawerID in drawerIDs {
                guard let drawer = try? await estate.getDrawers(ids: [drawerID]).first,
                      !drawer.content.isEmpty
                else { continue }
                laneDrawers.append((id: drawer.id, content: drawer.content))
            }
            // One vector-store write for the whole drain unit.
            do {
                try await self.writeStructuralFingerprints(
                    handle: handle, drawers: laneDrawers, now: encodeCompletedAt)
            } catch {
                GLKLog.kit.warning("fingerprint lane write failed for unit \(unitSessionID, privacy: .public): \(error, privacy: .public)")
            }
            if await self.vectorStores[handle] != nil {
                do {
                    try await self.foldContainerCentroidSources(handle, sourceIDs: drawerIDs, freshlyEncoded: true, now: encodeCompletedAt)
                } catch {
                    GLKLog.kit.warning("container centroid fold failed after encode: \(error, privacy: .public)")
                }
            }
        }
    }
}
