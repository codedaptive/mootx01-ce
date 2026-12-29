import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

extension StandingSignalScheduler {
    internal func enqueue(
        _ emission: SignalEmission,
        for signalID: SignalID,
        now: Date
    ) async throws {
        let envelope = SignalJobEnvelope(signalID: signalID, emission: emission)
        let payload = try envelope.encode()
        // QueueKit drains FIFO via the (physical, logical, node) sort
        // declared in PersistenceKitBackend §10; we feed monotonic HLCs
        // so within-tick enqueue order is preserved through the lane.
        // Physical time is the milliseconds-since-epoch convention the
        // HLC generator expects; `now` flows from the caller per the
        // determinism rule in GENIUSLOCUSKIT_SPEC I-8 (no Date() inside the engine).
        let physMillis = EpochMillis.from(now)
        let job = Job(
            id: JobID.generate(),
            streamID: streamID,
            submittedAt: try sendStamp(&hlcGenerator, now: physMillis),
            priority: 50,
            payload: payload,
            extensions: [
                "signal_id": .string(signalID.rawValue),
                "class_tag": .string(emission.classTag),
            ])
        try await queue.send(job)
    }
}
