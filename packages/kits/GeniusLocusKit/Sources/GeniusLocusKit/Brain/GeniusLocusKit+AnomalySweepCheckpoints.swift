import EngramLib
import Foundation
import QueueKit
import SubstrateTypes
import MootProductIdentity
import LocusKit
import OSLog
import SubstrateML

extension GeniusLocusKit {

    // MARK: Incremental duty form (§ DUTY_LIFECYCLE, § CHESTS)

    /// Checkpoint stream for the incremental sweep: one `cursor` row (the last
    /// audit HLC folded into container dirtiness) and one roster row per
    /// container keyed by its node id. Lives in the estate's queue database
    /// beside the other duty state; no schema, no migration. A container with
    /// no row has never been scored and is owed.
    static var anomalySweepStream: StreamID { StreamID(rawValue: "anomaly-sweep-checkpoints") }
    static var anomalySweepCursorID: JobID { JobID(rawValue: "cursor") }
    static func anomalySweepRosterID(containerNodeId: String) -> JobID {
        JobID(rawValue: containerNodeId.lowercased())
    }
    /// Audit events folded per debt read; bounded so a burst of writes costs
    /// a few passes, never one long one.
    static let anomalySweepAuditFold = 2_000

    struct AnomalySweepCursor: Codable, Sendable {
        var physicalTime: Int64
        var logicalCount: Int32
        var nodeID: Int32
        var hlc: HLC { HLC(physicalTime: physicalTime, logicalCount: logicalCount, nodeID: nodeID) }
        init(hlc: HLC) { physicalTime = hlc.physicalTime; logicalCount = hlc.logicalCount; nodeID = hlc.nodeID }
    }
    /// The roster row: the container, its room, whether a write touched it
    /// since its last scoring, and the exact integer sums of its members.
    /// `roster.entries` is the truth every pass reconciles against.
    struct AnomalySweepRosterRow: Codable, Sendable {
        var container: String
        var wing: String
        var room: String
        var dirty: Bool
        var roster: CohesionRoster
    }

    /// The content digest a roster entry is scored under: a drawer whose
    /// digest differs from its entry has different content than the sum was
    /// computed with.
    static func anomalyContentDigest(_ content: String) -> String {
        factSourceDigest(content)
    }

    func readRoster(_ checkpoints: QueueCheckpointStore, containerNodeId: String) async throws -> (Data?, AnomalySweepRosterRow?) {
        let data = try await checkpoints.read(id: Self.anomalySweepRosterID(containerNodeId: containerNodeId), stream: Self.anomalySweepStream)
        let row = try data.map { try JSONDecoder().decode(AnomalySweepRosterRow.self, from: $0) }
        return (data, row)
    }

    func writeRoster(_ checkpoints: QueueCheckpointStore, expected: Data?, row: AnomalySweepRosterRow, now: Date) async throws {
        let stamp = HLC(physicalTime: EpochMillis.from(now), logicalCount: 0, nodeID: 0)
        _ = try await checkpoints.compareAndSwap(id: Self.anomalySweepRosterID(containerNodeId: row.container),
            stream: Self.anomalySweepStream, expected: expected, payload: try JSONEncoder().encode(row), stamp: stamp)
    }
}
