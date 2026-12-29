import Foundation
import QueueKit
import SubstrateTypes

public extension IdentifierLengthFixtures {
    static var widestHLC: HLC { HLC(physicalTime: .min, logicalCount: .min, nodeID: -1) }

    static var combined: Int { QueueIdentifier.maxClaimIdentifierUTF8Bytes }

    func job(stream: String, id: String = JobID.generate().rawValue,
             at hlc: HLC = HLC(physicalTime: 1, logicalCount: 0, nodeID: 1)) -> Job {
        Job(id: JobID(rawValue: id), streamID: StreamID(rawValue: stream),
            submittedAt: hlc, priority: 50, payload: Data("p".utf8), extensions: [:])
    }

    func isInvalidIdentifier(_ error: any Error) -> Bool {
        if case QueueError.invalidIdentifier = error { return true }
        return false
    }

    var overLimitStream: String {
        String(repeating: "s", count: QueueIdentifier.maxStreamIDUTF8Bytes + 1)
    }

    var overLimitJobID: String { String(repeating: "j", count: Self.combined - 6 + 1) }
}
