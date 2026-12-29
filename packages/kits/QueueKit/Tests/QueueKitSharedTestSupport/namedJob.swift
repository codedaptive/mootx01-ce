import Foundation
import QueueKit
import SubstrateTypes

public func namedJob(stream: String, id: String, physical: Int64 = 1, payload: String = "") -> Job {
    Job(
        id: JobID(rawValue: id),
        streamID: StreamID(rawValue: stream),
        submittedAt: HLC(physicalTime: physical, logicalCount: 0, nodeID: 1),
        priority: 50,
        payload: Data(payload.utf8),
        extensions: [:])
}
