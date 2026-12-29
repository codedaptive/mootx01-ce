import Foundation
import QueueKit
import SubstrateTypes

internal extension GeniusLocusKit {
    /// Put one recall-side job on the estate's per-estate queue: mount the
    /// queue (`ensureDreamingQueue`), encode the payload, stamp the job from
    /// the estate's queue HLC at `now`, write the advanced HLC back and send.
    ///
    /// Every failure is logged at error level and returned as `.failed`;
    /// nothing throws, because a recall never fails on its side effects.
    /// A close, or a close and reopen, during the mount returns `.failed`
    /// with nothing stored or sent: the clock and queue belong to the open
    /// that closed.
    ///
    /// - Parameters:
    ///   - stream: The queue stream (`dreaming`, `recall-trace`).
    ///   - payload: The job body, JSON-encoded here.
    ///   - handle: The estate the recall ran against.
    ///   - now: The recall's instant; the HLC's physical time is its epoch millisecond.
    /// - Returns: `.queued` when the job was sent, else `.failed`.
    func sendRecallQueueJob(
        stream: String, payload: some Encodable, handle: EstateHandle, now: Date
    ) async -> QueuedJobOutcome {
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        let estateID = handle.estateUUID
        // `var`: HLCGenerator.send(now:) is mutating (it advances the logical clock).
        var queueHandle: (queue: QueueKit, hlc: HLCGenerator)
        do {
            queueHandle = try await ensureDreamingQueue(for: handle)
        } catch {
            GLKLog.kit.error(
                "RecallQueue: mount failed, \(stream, privacy: .public) job withheld (estate \(estateID, privacy: .public)): \(error.localizedDescription, privacy: .public)")
            return .failed
        }
        let body: Data
        do {
            body = try encodeRecallQueuePayload(payload)
        } catch {
            GLKLog.kit.error(
                "RecallQueue: \(stream, privacy: .public) payload encoding failed (estate \(estateID, privacy: .public)): \(error.localizedDescription, privacy: .public)")
            return .failed
        }
        // A refused stamp is never made up: the job is withheld and the
        // unchanged generator is not written back.
        let stamp: HLC
        do {
            stamp = try sendStamp(&queueHandle.hlc, now: EpochMillis.from(now))
        } catch {
            GLKLog.kit.error(
                "RecallQueue: HLC stamp refused, \(stream, privacy: .public) job withheld (estate \(estateID, privacy: .public)): \(error.localizedDescription, privacy: .public)")
            return .failed
        }
        // The mount was an await: after a close the clock would be cached
        // again for an estate that is gone, and the job sent to its queue.
        guard isStillOpen(handle, since: openGeneration) else { return .failed }
        // HLCGenerator is a value type: without this write-back every send
        // restarts from the same clock state and stamps collide.
        dreamingHLCs[handle] = queueHandle.hlc
        let job = Job(
            id: JobID.generate(), streamID: StreamID(rawValue: stream), submittedAt: stamp,
            priority: 50, payload: body, extensions: [:])
        do {
            try await queueHandle.queue.send(job)
            return .queued
        } catch {
            GLKLog.kit.error(
                "RecallQueue: \(stream, privacy: .public) enqueue failed (estate \(estateID, privacy: .public)): \(error.localizedDescription, privacy: .public)")
            return .failed
        }
    }
}
