// One function of 187 lines (`captureBatch`, 230 with its doc comment): it stays
// whole under the small-files conversion's no-logic-change rule.
import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public extension Estate {
    // MARK: - captureBatch — GLK_BATCH1

    /// File a batch of drawers into the estate in a single source transaction.
    ///
    /// ## Performance contract
    ///
    /// All wing/room node IDs are resolved upfront (with a per-call cache) so
    /// each unique wing/room pair hits the node table at most once. Then
    /// **every drawer** lands in ONE `storage.transaction()` via
    /// `DrawerStore.insertPreparedCaptureBatch` — a single commit for the entire
    /// batch, eliminating per-row fsyncs, and one source-mutation session, so
    /// the wing lexicon folds once per wing.
    ///
    /// ## Supersession
    ///
    /// The store writes captures in input order, resolving each predecessor
    /// through the transaction's rows, including earlier writes of this batch.
    /// Implicit selection matches state < 3 (active, pending or contested):
    /// active and contested supersede; pending refuses the whole batch without
    /// source writes; accepted is skipped. A named `priorID` overrides that
    /// selection and admits active, contested or accepted, inheriting lineage
    /// unless an explicit mismatch refuses. Successor, genesis audit, tunnel,
    /// predecessor flip and sealed audit share the batch transaction, with
    /// audit and HLC order following input order.
    ///
    /// ## Post-insert coverage
    ///
    /// After the batch transaction commits, container fingerprints
    /// (`containerFP.orIn`) are updated per drawer, outside it. Merkle rollup
    /// is explicitly deferred — it is not performed inline here; it runs via
    /// the reindex/rollup path (`recomputeAllMerkleRoots`) when triggered by
    /// the caller.
    ///
    /// - Parameter frames: Capture frames to insert. Empty input returns `[]`.
    /// - Parameter now: Required batch instant for on-demand nodes, coverage,
    ///   capture events and observer writes. Each row uses `captureDate ?? now`
    ///   for its filed time, event-time fallback, subject time, audit seed and
    ///   gate-count timestamps; audit HLC ticks never rewind physical time.
    /// - Returns: Stored drawers in the same order as `frames`.
    /// - Throws: `LocusKitError.invalidContent` for empty required fields,
    ///   lineage mismatch or state-gate refusal; `drawerNotFound` for a missing
    ///   named predecessor; `databaseUnavailable` if the estate root is missing;
    ///   any error from `insertPreparedCaptureBatch`, which rolls the whole batch back
    ///   (no drawer, flip, tunnel or audit event of the batch is written). Wing
    ///   and room nodes created on demand before the transaction stay.
    func captureBatch(_ frames: [CaptureFrame], now: Date) async throws -> [Drawer] {
        guard !frames.isEmpty else { return [] }

        // Validate every frame upfront — same guards as capture().
        for frame in frames {
            guard !frame.content.isEmpty else {
                throw LocusKitError.invalidContent("content must not be empty")
            }
            guard !frame.room.isEmpty else {
                throw LocusKitError.invalidContent("room must not be empty")
            }
            guard !frame.latticeAnchor.udcCode.isEmpty else {
                throw LocusKitError.invalidContent(
                    "latticeAnchor.udcCode must not be empty (spec I-5)")
            }
            guard !frame.addedBy.isEmpty else {
                throw LocusKitError.invalidContent("addedBy must not be empty")
            }
            guard !frame.embeddingModelID.isEmpty else {
                throw LocusKitError.invalidContent("embeddingModelID must not be empty")
            }
            // Same subject contract as capture() (SPEC B-18): 1–120 chars
            // when present; nil files as subject debt (B-21).
            if let subject = frame.subject {
                guard !subject.isEmpty, subject.count <= DrawerStore.subjectLengthContract else {
                    throw LocusKitError.invalidContent(
                        "subject must be 1–\(DrawerStore.subjectLengthContract) characters "
                        + "(got \(subject.count)); omit it entirely to file as subject debt"
                    )
                }
            }
        }

        // Resolve wing/room node IDs with a per-call cache. createNode is
        // idempotent — returns the existing node when already present, creates
        // it when absent.
        guard let root = try await nodeStore.rootNode() else {
            throw LocusKitError.databaseUnavailable(
                "captureBatch: estate root node not found — estate not provisioned")
        }
        // Maps "wing\0room" → (roomNodeId, wingName, roomName)
        struct NodeTriple { var roomNodeId: UUID; var wing: String; var room: String }
        var nodeCache: [String: NodeTriple] = [:]
        for frame in frames {
            let wingName = frame.wing ?? defaultWing()
            let key = "\(wingName)\0\(frame.room)"
            if nodeCache[key] == nil {
                let wingNode = try await nodeStore.createNode(
                    displayName: wingName, parentId: root.id, now: now)
                let roomNode = try await nodeStore.createNode(
                    displayName: frame.room, parentId: wingNode.id, now: now)
                nodeCache[key] = NodeTriple(
                    roomNodeId: roomNode.id, wing: wingName, room: frame.room)
            }
        }

        // Build Drawer objects with bitmaps — same logic as capture().
        // Carry the resolved wing/room names for the post-insert fingerprint step.
        struct PreparedItem {
            var drawer: Drawer
            var priorID: String?
            var lineageID: LineageID?
            var wing: String
            var room: String
        }
        var prepared: [PreparedItem] = []
        prepared.reserveCapacity(frames.count)
        for frame in frames {
            let wingName = frame.wing ?? defaultWing()
            let key = "\(wingName)\0\(frame.room)"
            let triple = nodeCache[key]!

            // Operational bitmap — capture channel + content kind + feature flags.
            let opBitmap = BitField.writeField(
                Int64(frame.kind.rawValue),
                into: BitField.writeField(Int64(frame.channel.rawValue),
                                          into: 0, shift: 0, width: 6),
                shift: 6, width: 6
            ) | (frame.featureFlags.rawValue & DrawerFeatureFlags.captureMask)

            // Adjective bitmap — state default 0, sensitivity, exportability, trust.
            let adjBitmap = BitField.writeField(
                Int64(frame.exportability.rawValue),
                into: BitField.writeField(
                    Int64(frame.sensitivity.rawValue),
                    into: 0, shift: 6, width: 6),
                shift: 12, width: 6)

            // Provenance bitmap — sourceType, channel, confirmation, confidence,
            // sensitivity (same layout as capture()).
            let provenanceBitmap = BitField.writeField(
                Int64(frame.provenanceSensitivity.rawValue),
                into: BitField.writeField(
                    Int64(frame.confidence.rawValue),
                    into: BitField.writeField(
                        Int64(frame.confirmation.rawValue),
                        into: BitField.writeField(
                            Int64(frame.provenanceChannel.rawValue),
                            into: BitField.writeField(
                                Int64(frame.sourceType.rawValue),
                                into: 0, shift: 0, width: 6),
                            shift: 6, width: 6),
                        shift: 18, width: 6),
                    shift: 24, width: 6),
                shift: 30, width: 6
            )

            // Per-record capture timestamp: when frame.captureDate is set
            // (the import field), that instant is used as filedAt and as the
            // HLC physical-time seed for this drawer. When absent, the batch
            // caller's `now` is used, as `capture` does.
            let drawerFiledAt = frame.captureDate ?? now
            // Chest placement (ADR-026, spec § 12), per drawer. A room's chests
            // change only when the room is re-binned, and a batch never re-bins,
            // so every frame of the batch reads the same chests. Each frame still
            // issues its own node query.
            let parentNodeId = try await nodeStore.placementParent(
                roomId: triple.roomNodeId, content: frame.content,
                hidden: Self.isHiddenForPlacement(frame.sensitivity))
            let drawer = Drawer(
                id: DrawerIDMint.mintDrawerID(),
                content: frame.content,
                parentNodeId: parentNodeId.uuidString,
                addedBy: frame.addedBy,
                filedAt: drawerFiledAt,
                eventTime: frame.eventTime ?? drawerFiledAt,
                embeddingModelID: frame.embeddingModelID,
                provenance: provenanceBitmap,
                adjectiveBitmap: adjBitmap,
                // Superseding drawers start with bit 27 clear; the span-encode
                // duty picks them up through spanIndexDebtBatch.
                operationalBitmap: opBitmap,
                lineageID: frame.lineageID ?? UUID(),
                udcCode: frame.latticeAnchor.udcCode,
                udcFacets: frame.latticeAnchor.udcFacets,
                wikidataQID: frame.latticeAnchor.wikidataQID,
                wikidataQidsSecondary: frame.latticeAnchor.wikidataQidsSecondary,
                // Subject trio at birth — identical translation to capture().
                // subjectAt uses drawerFiledAt so the subject timestamp
                // is consistent with the drawer's ingest clock.
                subject: frame.subject,
                subjectPipelineVersion: frame.subject == nil ? nil : DrawerStore.subjectPipelineAIV1,
                subjectAt: frame.subject == nil ? nil : drawerFiledAt
            )
            prepared.append(PreparedItem(drawer: drawer, priorID: frame.priorID,
                                         lineageID: frame.lineageID,
                                         wing: triple.wing, room: triple.room))
        }

        // Every drawer in ONE transaction, in input order; the store decides
        // fresh vs superseding per drawer inside it.
        let stored = try await store.insertPreparedCaptureBatch(prepared.map {
            DrawerStore.CaptureInput(drawer: $0.drawer, priorID: $0.priorID, lineageID: $0.lineageID)
        }, now: now)
        for index in prepared.indices {
            prepared[index].drawer = stored[index]
        }

        // Container fingerprints are OR-folded after the commit, so a batch
        // that rolled back adds no coverage. NT_R1: the Merkle rollup is
        // deliberately omitted from the batch path; it is deferred to
        // rollupAllMerkleRoots via moot_reindex.
        for item in prepared {
            try await containerFP.orIn(
                wing: item.wing, room: item.room,
                adjective: item.drawer.adjectiveBitmap,
                operational: item.drawer.operationalBitmap,
                provenance: item.drawer.provenance,
                now: now)
        }

        // Emit telemetry for every inserted drawer.
        let estateTag = estateUUID.uuidString
        let ts = now.timeIntervalSince1970
        for item in prepared {
            Intellectus.report(.event(
                kind: .capture,
                nounType: Int(NounType.drawer.rawValue),
                rowID: item.drawer.id,
                estate: estateTag,
                ts: ts
            ))
        }

        // Return drawers in input order.
        return prepared.map(\.drawer)
    }
}
