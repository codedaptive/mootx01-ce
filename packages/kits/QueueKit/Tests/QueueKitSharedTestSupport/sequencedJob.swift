import Foundation
import QueueKit
import SubstrateTypes

public func sequencedJob(stream: StreamID, seq: Int = 0) -> Job {
    Job(
        id: JobID.generate(),
        streamID: stream,
        submittedAt: HLC(
            physicalTime: 1_700_000_000_000 + Int64(seq),
            logicalCount: 0, nodeID: 1),
        priority: 50,
        payload: Data("payload-\(seq)".utf8),
        extensions: [:])
}
