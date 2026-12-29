import Foundation
import PersistenceKit

extension DrawerStore {
    /// The tunnel counts by state (`TunnelStateCounts`) over every tunnel row,
    /// tombstoned rows included. No row is decoded.
    ///
    /// Six counts through the row store, each over `operationalBitmap`: the
    /// retired, endorsed and contested bits; lifecycle raw 1 (proposed) and
    /// raw 2 (superseded); and withdrawn as the decoded state, raw 3 or any
    /// raw 4-7 (bit 5 set), in one count. On SQLite and PostgreSQL each count
    /// is one SQL `COUNT`; on InMemory the row store selects the matching
    /// rows and counts them.
    public func countTunnelStates() async throws -> TunnelStateCounts {
        let bitmap = Column(table: "tunnels", name: "operationalBitmap")
        let lifecycleMask: Int64 = 0b111 << 3
        func count(_ predicate: StoragePredicate) async throws -> Int {
            try await storage.rowStore.count(table: "tunnels", where: predicate)
        }
        func lifecycle(_ state: TunnelLifecycle) -> StoragePredicate {
            .bitwiseEq(bitmap, expected: Int64(state.rawValue) << 3, mask: lifecycleMask)
        }
        return TunnelStateCounts(
            retired: try await count(.bitmaskAll(bitmap, mask: Tunnel.isRetiredBit)),
            endorsed: try await count(.bitmaskAll(bitmap, mask: Tunnel.isEndorsedBit)),
            contested: try await count(.bitmaskAll(bitmap, mask: Tunnel.isContestedBit)),
            proposed: try await count(lifecycle(.proposed)),
            superseded: try await count(lifecycle(.superseded)),
            withdrawn: try await count(.or([lifecycle(.withdrawn), .bitmaskAll(bitmap, mask: 0b100 << 3)])))
    }
}
