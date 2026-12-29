// Support.swift
//
// Shared setup for the tests in this folder: value snapshots of a Substrate,
// compared whole to show a refused write changed nothing.

import Foundation
@testable import SubstrateLib
import SubstrateTypes

struct RowSnapshot: Equatable {
    let id: UUID
    let nounType: NounType
    let state: RowState
    let adjectiveBitmap: Int64
    let operationalBitmap: Int64
    let provenanceBitmap: Int64
    let fingerprint: Fingerprint256
    let latticeAnchor: LatticeAnchor
    let lineageId: UUID?
    let content: Data?

    init(_ row: Row) {
        id = row.id
        nounType = row.nounType
        state = row.state
        adjectiveBitmap = row.adjectiveBitmap
        operationalBitmap = row.operationalBitmap
        provenanceBitmap = row.provenanceBitmap
        fingerprint = row.fingerprint
        latticeAnchor = row.latticeAnchor
        lineageId = row.lineageId
        content = row.content
    }
}

struct BitmapSnapshot: Equatable {
    let adjective: Int64
    let operational: Int64
    let provenance: Int64

    init(_ values: (adjective: Int64, operational: Int64, provenance: Int64)) {
        adjective = values.adjective
        operational = values.operational
        provenance = values.provenance
    }
}

struct EventSnapshot: Equatable {
    let eventID: UUID
    let estateUuid: UUID
    let rowId: UUID
    let hlc: HLC
    let verb: String
    let beforeBitmaps: BitmapSnapshot?
    let afterBitmaps: BitmapSnapshot
    let beforeLatticeAnchor: LatticeAnchor?
    let afterLatticeAnchor: LatticeAnchor
    let actor: String
    let reason: String?

    init(_ event: AuditEvent) {
        eventID = event.eventID
        estateUuid = event.estateUuid
        rowId = event.rowId
        hlc = event.hlc
        verb = event.verb
        beforeBitmaps = event.beforeBitmaps.map { BitmapSnapshot($0) }
        afterBitmaps = BitmapSnapshot(event.afterBitmaps)
        beforeLatticeAnchor = event.beforeLatticeAnchor
        afterLatticeAnchor = event.afterLatticeAnchor
        actor = event.actor
        reason = event.reason
    }
}

struct SubstrateSnapshot: Equatable {
    let hlc: HLC
    let rows: [UUID: RowSnapshot]
    let rowCountActive: Int64
    let matrixF: MatrixF
    let matrixO: MatrixO
    let matrixT: MatrixT
    let auditEvents: [EventSnapshot]

    init(_ substrate: Substrate) {
        hlc = substrate.hlc
        rows = substrate.rows.mapValues { RowSnapshot($0) }
        rowCountActive = substrate.rowCountActive
        matrixF = substrate.matrixF
        matrixO = substrate.matrixO
        matrixT = substrate.matrixT
        auditEvents = substrate.auditEvents.map { EventSnapshot($0) }
    }
}
