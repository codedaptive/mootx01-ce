import Foundation
import QueueKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Send one job on `kind`'s stream unless one is already pending there, and mark the kind
    /// queued, keeping the first send's `now` as the census's queued time. Returns whether a job was sent. A close, or a close and reopen, since
    /// `openGeneration` throws `estateNotOpen` before the pending mark, the clock store and
    /// the send. A failed pending count, payload encode or send throws its queue
    /// `DutyBatchStep` failure; a refused HLC stamp throws `counterExhausted`.
    func sendDutyJob(_ kind: DutyKind, in handle: EstateHandle, now: Date,
                     since openGeneration: UInt64?) async throws -> Bool {
        let (queue, hlcValue) = try await ensureDreamingQueue(for: handle)
        if try await DutyBatchStep.pendingCount(kind).run({ try await queue.pendingCount(stream: kind.streamID) }) > 0 {
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            dutyQueued[handle, default: []].insert(kind)
            return false
        }
        var hlc = hlcValue
        let payload = try await DutyBatchStep.payload(kind).run {
            try JSONEncoder().encode(DutyJobPayload(estateUUID: handle.estateUUID, duty: kind))
        }
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        let stamp = try sendStamp(&hlc, now: EpochMillis.from(now))
        dreamingHLCs[handle] = hlc
        let job = Job(
            id: JobID.generate(),
            streamID: kind.streamID,
            submittedAt: stamp,
            priority: 40,
            payload: payload,
            extensions: ["duty": .string(kind.rawValue)])
        try await DutyBatchStep.send(kind).run { try await queue.send(job) }
        if isStillOpen(handle, since: openGeneration) {
            dutyQueued[handle, default: []].insert(kind)
            if dutyCensusByHandle[handle, default: DutyCensus()].queuedAt[kind] == nil {
                dutyCensusByHandle[handle, default: DutyCensus()].queuedAt[kind] = now
            }
        }
        return true
    }
}
