import EngramLib
import Foundation
import QueueKit
import SubstrateTypes
import MootProductIdentity
import LocusKit
import OSLog
import SubstrateML

extension GeniusLocusKit {

    /// Mark one container owed a scoring, keeping its roster so the next
    /// pass is incremental, and add it to the retained owed set. The
    /// caller (reanchor) names containers under capacity.
    func markAnomalySweepContainerDirty(_ container: AnomalyContainer, for handle: EstateHandle, now: Date) async throws {
        let checkpoints = try await factCheckpoints(handle)
        try await writeAnomalySweepDirty(checkpoints, container: container, now: now)
        noteAnomalySweepOwed(container, for: handle)
    }

    /// The durable half of a dirty mark: the roster row written dirty. A
    /// container with no row yet gets an empty one (owed by construction
    /// either way; the row records the room so a listing can name it).
    func writeAnomalySweepDirty(_ checkpoints: QueueCheckpointStore, container: AnomalyContainer, now: Date) async throws {
        let (data, existing) = try await readRoster(checkpoints, containerNodeId: container.nodeId)
        var row = existing ?? AnomalySweepRosterRow(container: container.nodeId.lowercased(), wing: container.wing,
                                                     room: container.room, dirty: true, roster: CohesionRoster())
        row.dirty = true
        try await writeRoster(checkpoints, expected: data, row: row, now: now)
    }
}
