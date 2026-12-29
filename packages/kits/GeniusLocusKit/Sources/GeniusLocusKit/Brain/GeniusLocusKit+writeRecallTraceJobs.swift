import Foundation
import LocusKit
import QueueKit

/// Jobs per write transaction: eight recalls' rows go in together, so a
/// transaction stays short beside a foreground call (designer ruling #88291).
private let recallTraceBatchJobs = 8

internal extension GeniusLocusKit {
    /// Move queued `recall-trace` jobs into `recall_trace`: the writer core
    /// behind `writeQueuedRecallTraces` (gated) and `drainRecallTraces`
    /// (ungated).
    ///
    /// Runs one at a time per handle: each call waits for the call before it
    /// on the same handle to finish. The kit is an actor, but an actor is
    /// reentrant across awaits, so without the chain a reader's drain could
    /// read while a writer's transaction is still in flight and miss rows it
    /// should count.
    ///
    /// - Parameters:
    ///   - handle: The estate whose trace stream to write.
    ///   - gate: Read before each batch; while it is busy the pass stops with
    ///     `gaveWay`. Nil writes regardless (a reader may itself hold a
    ///     foreground ticket).
    /// - Returns: The pass's counts. A frozen handle, or one whose estate or
    ///   queue cannot be reached, returns an empty report (logged).
    func writeRecallTraceJobs(_ handle: EstateHandle, gate: ForegroundGate?) async -> RecallTraceWriteReport {
        let previous = recallTraceWriteChains[handle]
        let pass = Task {
            _ = await previous?.value
            return await self.runRecallTraceJobs(handle, gate: gate)
        }
        recallTraceWriteChains[handle] = pass
        let report = await pass.value
        if recallTraceWriteChains[handle] == pass { recallTraceWriteChains[handle] = nil }
        return report
    }

    /// One writer pass: claim up to `recallTraceBatchJobs` jobs at a time
    /// and write each batch (`writeRecallTraceBatch`) until the stream is
    /// empty or the gate is busy. Jobs not written are released after the
    /// last claim: a released job returns to the head of the stream, so
    /// releasing it at once would hand it straight back to the next claim.
    private func runRecallTraceJobs(_ handle: EstateHandle, gate: ForegroundGate?) async -> RecallTraceWriteReport {
        guard !matrixFrozenHandles.contains(handle) else { return RecallTraceWriteReport() }
        let estate: LocusKit.Estate
        let queue: QueueKit
        do {
            estate = try self.estate(for: handle)
            queue = try await ensureDreamingQueue(for: handle).queue
        } catch {
            GLKLog.kit.error(
                "RecallTraceWriter: estate or queue unavailable (estate \(handle.estateUUID, privacy: .public)): \(error, privacy: .public)")
            return RecallTraceWriteReport()
        }
        var report = RecallTraceWriteReport()
        var held: [ClaimedQueueJob] = []
        while true {
            if gate?.isBusy == true {
                report = report.adding(RecallTraceWriteReport(gaveWay: true))
                break
            }
            let claimed: [ClaimedQueueJob]
            do {
                claimed = try await queue.drain(
                    stream: StreamID(rawValue: RecallTraceJob.streamID), limit: recallTraceBatchJobs)
            } catch {
                GLKLog.kit.error(
                    "RecallTraceWriter: claim failed (estate \(handle.estateUUID, privacy: .public)): \(error, privacy: .public)")
                break
            }
            if claimed.isEmpty { break }
            let batch = await writeRecallTraceBatch(claimed, estate: estate, queue: queue, handle: handle)
            report = report.adding(batch.report)
            held += batch.held
        }
        for claim in held {
            do {
                try await queue.release(claim.job.id, session: claim.sessionID)
            } catch {
                GLKLog.kit.error(
                    "RecallTraceWriter: release of job \(claim.job.id.rawValue, privacy: .public) failed (estate \(handle.estateUUID, privacy: .public)): \(error, privacy: .public)")
            }
        }
        return report
    }
}
