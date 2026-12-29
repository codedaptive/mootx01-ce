import Foundation
import QueueKit
import SubstrateTypes

public func numberedJob(_ seq: Int, stream: StreamID = StreamID(rawValue: "encode")) -> Job {
    Job(
        id: JobID(rawValue: String(format: "job-%04d", seq)),
        streamID: stream,
        submittedAt: HLC(
            physicalTime: 1_700_000_000_000 + Int64(seq),
            logicalCount: 0, nodeID: 1),
        priority: 50,
        payload: Data("payload-\(seq)".utf8),
        extensions: [:])
}
