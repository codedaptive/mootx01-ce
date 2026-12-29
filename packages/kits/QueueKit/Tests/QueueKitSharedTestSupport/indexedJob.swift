import Foundation
import QueueKit
import SubstrateTypes

public func indexedJob(_ i: Int, stream: String = "encode") -> Job {
    Job(
        id: JobID.generate(),
        streamID: StreamID(rawValue: stream),
        submittedAt: HLC(
            physicalTime: 1_700_000_000_000 + Int64(i), logicalCount: 0, nodeID: 1),
        priority: 50,
        payload: Data(),
        extensions: [:])
}
