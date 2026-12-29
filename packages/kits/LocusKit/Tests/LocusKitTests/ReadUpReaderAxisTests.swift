// ReadUpReaderAxisTests.swift
//
// Ruling R-128: the three LocusKit readers that gate on a sensitivity or state
// raw read it UP and fail closed on every sensitivity and state raw 0...63, not
// only on the declared raws (sensitivity tiers 0, 16, 32, 48). The readers are:
//   1. the expunge unlock on the target (`DrawerStore.expungeGated`, the
//      target tier check) and on each lineage sibling (the sibling tier check);
//   2. the tunnel stamp on each endpoint drawer (`DrawerStore.stampedTunnel`);
//   3. the sensitivity repair on the stored tunnel tier
//      (`DrawerStore.updateTunnelAdjBitmap`).
// The caller's own tier is refused by `FactSourceRegrade.unfileableAccess`
// unless it is one of the declared raws, and a refused call writes nothing.
//
// The expectations below are written from the contract, not read back from
// `AdjectiveSensitivity.upward`: `contractTier` spells out the table, so a
// reader that decodes differently fails the vector rather than agreeing with
// itself. The Rust port asserts the same vectors.
//
// Bit layout (cookbook §2.3): state bits 0-5, sensitivity bits 6-11,
// exportability bits 12-17, trust bits 18-23. Each vector places its raw in the
// field under test and leaves the other fields at their declared zero value.

import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite("Read-up readers fail closed on every sensitivity and state raw 0...63", .scratchDirectory)
struct ReadUpReaderAxisTests {

    let now = Date(timeIntervalSince1970: 1_790_000_000)

    /// The four declared sensitivity raws (bits 6-11), per `AdjectiveSensitivity`.
    let declaredSensitivity: Set<Int64> = [0, 16, 32, 48]

    /// The declared ceilings a caller can unlock to, lowest to highest.
    let ceilings: [AdjectiveSensitivity] = [.normal, .elevated, .restricted, .secret]

    /// The declared state raws (bits 0-5): cluster A 0-3, cluster B 16-19, the
    /// terminal rejected raw 32 and the tombstone 33. Every other raw is undeclared.
    let declaredStates: Set<Int64> = [0, 1, 2, 3, 16, 17, 18, 19, 32, 33]

    /// The tier a sensitivity raw reads up to, written out from the contract:
    /// 0 is normal, 1-16 elevated, 17-32 restricted, and 33-63 secret. Kept
    /// apart from `AdjectiveSensitivity.upward` so the expectation is not the
    /// code under test.
    func contractTier(_ raw: Int64) -> AdjectiveSensitivity {
        switch raw {
        case 0: return .normal
        case 1...16: return .elevated
        case 17...32: return .restricted
        default: return .secret
        }
    }

    /// A drawer in declared live state active (raw 0), with its own lineage
    /// unless `lineage` is given. The vectors set the adjective bitmap with a
    /// direct row update after filing (`overwrite`, or one transaction of such
    /// updates), so the row carries the raw under test the way a foreign or
    /// corrupt write would.
    func drawer(_ content: String, lineage: UUID = UUID()) -> Drawer {
        Drawer(id: UUID().uuidString, content: content, parentNodeId: "test-parent", addedBy: "test-agent",
               filedAt: now, embeddingModelID: "minilm-v6", lineageID: lineage)
    }

    /// A room-level tunnel with optional drawer endpoints, given `adjective` as its bitmap.
    func tunnel(_ id: String, adjective: Int64 = 0, source: String? = nil,
                target: String? = nil) -> Tunnel {
        Tunnel(id: id, sourceWing: "w", sourceRoom: "r", sourceDrawerId: source,
               targetWing: "w", targetRoom: "r2", targetDrawerId: target,
               label: "references", adjectiveBitmap: adjective, addedBy: "test-agent", filedAt: now)
    }

    /// Writes `values` straight onto the row, as a foreign or corrupt write would.
    func overwrite(_ storage: any Storage, table: String, id: String,
                   _ values: [String: TypedValue]) async throws {
        _ = try await storage.rowStore.update(table: table, values: values,
            where: .eq(Column(table: table, name: "id"), .text(id)))
    }

    /// The stored row with id `id`, or a failed requirement.
    func row(_ storage: any Storage, table: String, id: String) async throws -> StorageRow {
        try #require(try await storage.rowStore.query(table: table,
            where: .eq(Column(table: table, name: "id"), .text(id))).first, "\(id): no \(table) row")
    }

    /// The 64-bit adjective bitmap of a stored row, or nil when the column is absent.
    func adjective(_ row: StorageRow) -> Int64? {
        guard case .some(.bitmap(let value)) = row["adjectiveBitmap"] else { return nil }
        return value
    }
}
