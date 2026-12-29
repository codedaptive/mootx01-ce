import Foundation
import PersistenceKit
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

extension ContainerFingerprintStore {
    static func stringValueOf(_ v: TypedValue?) -> String {
        if case let .text(s)? = v { return s }
        return ""
    }

    // MARK: - Write and decode

    func put(wing: String, room: String,
                     _ fp: ContainerFingerprint, now: Date) async throws {
        try await storage.rowStore.upsert(
            table: Self.table,
            values: Self.rowValues(wing: wing, room: room, fp, now: now),
            conflictColumns: ["wing", "room"])
    }

    static let table = "container_fingerprints"

    /// The predicate naming one container's row.
    static func rowPredicate(wing: String, room: String) -> StoragePredicate {
        .and([
            .eq(Column(table: table, name: "wing"), .text(wing)),
            .eq(Column(table: table, name: "room"), .text(room))
        ])
    }

    /// Every column of one container row.
    static func rowValues(wing: String, room: String,
                                  _ fp: ContainerFingerprint, now: Date) -> [String: TypedValue] {
        [
            "wing": .text(wing),
            "room": .text(room),
            "adjectiveOR": .bitmap(fp.adjective),
            "operationalOR": .bitmap(fp.operational),
            "provenanceOR": .bitmap(fp.provenance),
            "operationalAND": .bitmap(fp.operationalAnd),
            "updatedAt": .timestamp(now)
        ]
    }

    static func fingerprintFromRow(_ row: StorageRow) -> ContainerFingerprint {
        ContainerFingerprint(adjective: int64(row["adjectiveOR"]),
                             operational: int64(row["operationalOR"]),
                             provenance: int64(row["provenanceOR"]),
                             operationalAnd: int64OrMinusOne(row["operationalAND"]))
    }

    private static func int64(_ v: TypedValue?) -> Int64 {
        switch v {
        case let .bitmap(i)?: return i
        case let .int(i)?: return i
        default: return 0
        }
    }

    /// Read an Int64 bitmap value, defaulting to -1 (AND-identity) when
    /// the column value is missing or not an integer.
    private static func int64OrMinusOne(_ v: TypedValue?) -> Int64 {
        switch v {
        case let .bitmap(i)?: return i
        case let .int(i)?: return i
        default: return -1
        }
    }
}
