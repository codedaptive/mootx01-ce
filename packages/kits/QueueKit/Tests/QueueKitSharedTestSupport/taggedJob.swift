import Foundation
import QueueKit
import SubstrateTypes

public func taggedJob(_ tag: String, stream: String = "encode") -> Job {
    Job(
        id: JobID.generate(),
        streamID: StreamID(rawValue: stream),
        submittedAt: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1),
        priority: 50,
        payload: Data(tag.utf8))
}
