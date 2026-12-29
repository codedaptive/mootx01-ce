import Foundation
import QueueKit
import SubstrateTypes

public func job(_ id: String, _ stream: StreamID, _ hlc: HLC) -> Job {
    Job(id: JobID(rawValue: id), streamID: stream, submittedAt: hlc,
        priority: 50, payload: Data(id.utf8), extensions: [:])
}
