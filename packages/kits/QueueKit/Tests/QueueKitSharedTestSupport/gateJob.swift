import QueueKit
import SubstrateTypes

public func gateJob(_ id: String, _ stream: StreamID, _ physical: Int64) -> Job {
    job(id, stream, HLC(physicalTime: physical, logicalCount: 0, nodeID: 1))
}
