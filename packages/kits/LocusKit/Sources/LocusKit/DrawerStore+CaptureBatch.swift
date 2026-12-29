// DrawerStore+CaptureBatch.swift
//
// Batch capture in one transaction, and the lineage siblings it supersedes.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Write materialized drawers using implicit lineage selection, in one
    /// source transaction. Callers with frame metadata use
    /// `insertPreparedCaptureBatch` so named predecessor intent is retained.
    /// `now` is the batch observer clock; each drawer's `filedAt` seeds its
    /// audit ticks and gate-count timestamps.
    internal func insertCaptureBatch(_ drawers: [Drawer], now: Date) async throws {
        _ = try await insertPreparedCaptureBatch(drawers.map { CaptureInput(drawer: $0) }, now: now)
    }

    /// Write prepared captures in input order in ONE source transaction.
    /// Predecessor lookup sees earlier writes of this batch. Implicit selection
    /// matches state < 3, skipping accepted, in filedAt DESC then id DESC order;
    /// pending refuses with no source writes. Named selection inherits lineage,
    /// unless an explicit mismatch refuses, and flips the named prior followed
    /// by every active/contested sibling in that order. A pending sibling refuses
    /// before writing; accepted siblings stay. Any failure rolls every drawer,
    /// tunnel, flip and audit back.
    /// One source-mutation session finishes the whole batch, once per wing.
    /// Observer writes and finish share the supplied batch `now`, so historical
    /// row dates do not backdate derived observer rows. Capture/flip HLC ticks
    /// follow input order, seeded from each `filedAt` without rewinding the HLC;
    /// gate-count timestamps also use each `filedAt`.
    /// Returns the inserted drawers, including inherited lineage, in that order.
    internal func insertPreparedCaptureBatch(_ inputs: [CaptureInput], now: Date) async throws -> [Drawer] {
        guard !inputs.isEmpty else { return [] }
        // Generating fingerprint families is costly; share one across the batch.
        let families = EstateFingerprintFamilies(estateUUID: estateUuid.uuidString)
        return try await sourceTransaction(isolation: .serializable, now: now) { txn in
            var stored: [Drawer] = []
            stored.reserveCapacity(inputs.count)
            for input in inputs {
                stored.append(try await self.captureInTransaction(
                    input, now: input.drawer.filedAt, families: families, txn: txn))
            }
            return stored
        }
    }

    /// Resolve capture intent and run the complete cascade through the open
    /// source transaction. Named captures refuse pending siblings before writes,
    /// then flip the named prior and every active/contested sibling (newest filedAt,
    /// then highest id first), leaving accepted siblings untouched. Each flipped
    /// row gets exactly one outgoing `supersedes` tunnel from the new drawer.
    func captureInTransaction(
        _ input: CaptureInput, now: Date, families: EstateFingerprintFamilies? = nil,
        txn: any StorageTransaction
    ) async throws -> Drawer {
        let rows = txn.rowStore
        var d = input.drawer
        let priorID: String?
        let siblingIDs: [String]
        if let namedID = input.priorID {
            let priorRow = try await LocusID.preferredRow(table: "drawers", id: namedID, rows: rows)
            guard let priorRow else {
                throw LocusKitError.drawerNotFound(id: namedID)
            }
            let lineage = try Self.drawerFromRow(priorRow).lineageID
            if let explicitLineage = input.lineageID, explicitLineage != lineage {
                throw LocusKitError.invalidContent("capture lineage must match the named predecessor's lineage")
            }
            siblingIDs = try await lineageSiblingsForSupersession(
                lineageID: lineage, excludingID: d.id, priorID: namedID, rows: rows)
            // Drawer is immutable: change only lineage, preserving every field
            // from preparation, including import clocks and subject metadata.
            d = Drawer(
                id: d.id, content: d.content, parentNodeId: d.parentNodeId,
                sourceFile: d.sourceFile, chunkIndex: d.chunkIndex,
                addedBy: d.addedBy, filedAt: d.filedAt, eventTime: d.eventTime,
                embeddingModelID: d.embeddingModelID, tombstonedAt: d.tombstonedAt,
                removedByBatch: d.removedByBatch, provenance: d.provenance,
                adjectiveBitmap: d.adjectiveBitmap, operationalBitmap: d.operationalBitmap,
                lineageID: lineage, udcCode: d.udcCode, udcFacets: d.udcFacets,
                wikidataQID: d.wikidataQID, wikidataQidsSecondary: d.wikidataQidsSecondary,
                sscFacts: d.sscFacts, subject: d.subject,
                subjectPipelineVersion: d.subjectPipelineVersion, subjectAt: d.subjectAt)
            priorID = namedID
        } else {
            priorID = try await findActivePredecessor(
                lineageID: d.lineageID, excludingID: d.id, in: rows)
            siblingIDs = []
        }
        if let priorID {
            try await addDrawerWithCascade(d, priorIDs: [priorID] + siblingIDs, families: families, txn: txn)
        } else {
            try await gatedCaptureBody(d, now: now, families: families)(txn)
        }
        return d
    }

    /// Resolve a named prior's active/contested siblings in head order, excluding
    /// the new drawer and the named prior. A pending sibling anywhere in this
    /// snapshot refuses before writes, naming the first pending row in head order.
    /// Accepted siblings are outside the predicate and remain untouched.
    func lineageSiblingsForSupersession(
        lineageID: UUID, excludingID: String, priorID: String, rows: any RowStore
    ) async throws -> [String] {
        let siblings = try await rows.query(
            table: "drawers",
            where: .and([
                .idEq(Column(table: "drawers", name: "lineageID"), lineageID),
                .not(.idEq(Column(table: "drawers", name: "id"), excludingID)),
                .not(.idEq(Column(table: "drawers", name: "id"), priorID)),
                .lt(Column(table: "drawers", name: "g_state_cluster"), .int(3))
            ]),
            orderBy: Self.lineageHeadOrder, limit: nil, offset: nil)
        if let pending = siblings.first(where: { Self.int64($0["g_state_cluster"]) == Int64(State.pending.rawValue) }) {
            let id = Self.string(pending["id"])
            throw LocusKitError.disciplineViolation(
                from: State.pending.rawValue, to: State.superseded.rawValue,
                reason: "cannot supersede a pending memory; confirm or reject it first (pending memory \(id))")
        }
        return siblings.map { Self.string($0["id"]) }
    }
}
