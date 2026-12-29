import Foundation
import LocusKit
import PersistenceKit
import QueueKit

internal extension GeniusLocusKit {
    /// Write one claimed batch of `recall-trace` jobs into `recall_trace`.
    ///
    /// Every row of the batch goes in through one `insertRecallTraces` call
    /// (one source transaction) stamped with the latest `recalled_at_millis`
    /// in the batch, so the write needs no clock. The batch's jobs are then
    /// acked. When that insert fails each job is written alone, stamped with
    /// its own recall instant, so only a failing recall stays queued. A job
    /// whose insert fails but whose row ids are all already in `recall_trace`
    /// (a batch that committed and lost its ack) counts as written and is
    /// acked. A payload that does not decode is replied Blocked and logged:
    /// it never decodes on a later claim either.
    ///
    /// - Returns: The batch's counts, and the jobs to release at the end of
    ///   the pass (jobs not written, and a batch whose ack the test seam
    ///   dropped). The core releases them only after its last claim, so a
    ///   later claim in the same pass reaches the jobs queued behind them.
    func writeRecallTraceBatch(
        _ claimed: [ClaimedQueueJob], estate: LocusKit.Estate, queue: QueueKit, handle: EstateHandle
    ) async -> (report: RecallTraceWriteReport, held: [ClaimedQueueJob]) {
        var decoded: [(claim: ClaimedQueueJob, job: RecallTraceJob)] = []
        for claim in claimed {
            do {
                decoded.append((claim, try JSONDecoder().decode(RecallTraceJob.self, from: claim.job.payload)))
            } catch {
                GLKLog.kit.error(
                    "RecallTraceWriter: undecodable job \(claim.job.id.rawValue, privacy: .public) replied blocked (estate \(handle.estateUUID, privacy: .public)): \(error, privacy: .public)")
                await replyRecallTraceJobs([claim.job.id], status: .blocked, queue: queue, handle: handle)
            }
        }
        guard let latest = decoded.map(\.job.recalledAtMillis).max() else {
            return (RecallTraceWriteReport(), [])
        }
        let rows = decoded.flatMap { $0.job.items() }
        do {
            try await insertQueuedRecallTraces(rows, estate: estate, now: ISO8601.date(epochMilliseconds: latest))
            let report = RecallTraceWriteReport(jobsWritten: decoded.count, rowsWritten: rows.count, transactions: 1)
            if _testRecallTraceAckLoss {
                _testRecallTraceAckLoss = false
                return (report, decoded.map(\.claim))
            }
            await replyRecallTraceJobs(decoded.map(\.claim.job.id), status: .done, queue: queue, handle: handle)
            return (report, [])
        } catch {
            GLKLog.kit.error(
                "RecallTraceWriter: batch of \(decoded.count, privacy: .public) jobs failed, retrying each alone (estate \(handle.estateUUID, privacy: .public)): \(error, privacy: .public)")
        }
        var report = RecallTraceWriteReport(transactions: 1)
        var held: [ClaimedQueueJob] = []
        var written: [JobID] = []
        for entry in decoded {
            if await writeRecallTraceJobAlone(entry.job, estate: estate) {
                report = report.adding(RecallTraceWriteReport(
                    jobsWritten: 1, rowsWritten: entry.job.rows.count, transactions: 1))
                written.append(entry.claim.job.id)
            } else {
                report = report.adding(RecallTraceWriteReport(jobsHeld: 1, transactions: 1))
                held.append(entry.claim)
                GLKLog.kit.error(
                    "RecallTraceWriter: job \(entry.claim.job.id.rawValue, privacy: .public) not written, stays queued (estate \(handle.estateUUID, privacy: .public))")
            }
        }
        await replyRecallTraceJobs(written, status: .done, queue: queue, handle: handle)
        return (report, held)
    }

    /// One job in its own transaction at its own recall instant; on failure,
    /// true only when every row id is already in `recall_trace`, read through
    /// LocusKit's window read at that instant (both ends inclusive).
    private func writeRecallTraceJobAlone(_ job: RecallTraceJob, estate: LocusKit.Estate) async -> Bool {
        let recalledAt = ISO8601.date(epochMilliseconds: job.recalledAtMillis)
        do {
            try await insertQueuedRecallTraces(job.items(), estate: estate, now: recalledAt)
            return true
        } catch {
            do {
                let present = Set(try await estate.recentRecallTraces(since: recalledAt, now: recalledAt).map(\.id))
                return job.rows.allSatisfy { present.contains($0.id) }
            } catch {
                GLKLog.kit.error("RecallTraceWriter: written-row check failed: \(error, privacy: .public)")
                return false
            }
        }
    }

    private func insertQueuedRecallTraces(_ rows: [RecallTraceItem], estate: LocusKit.Estate, now: Date) async throws {
        if let forced = _testRecallTraceInsertError,
           _testRecallTraceInsertRecalledAtMillis.map({ millis in
               rows.contains { ISO8601.epochMilliseconds(from: $0.recalledAt) == millis }
           }) ?? true {
            throw forced
        }
        try await estate.insertRecallTraces(rows, now: now)
    }

    /// Reply terminal `status` to `ids` in one pass; a failed reply is logged
    /// and its jobs stay in flight until the queue reclaims them.
    private func replyRecallTraceJobs(
        _ ids: [JobID], status: ObservationStatus, queue: QueueKit, handle: EstateHandle
    ) async {
        guard !ids.isEmpty else { return }
        do {
            try await queue.reply(batch: ids.map { (jobID: $0, status: status) })
        } catch {
            GLKLog.kit.error(
                "RecallTraceWriter: reply \(status.rawValue, privacy: .public) to \(ids.count, privacy: .public) jobs failed (estate \(handle.estateUUID, privacy: .public)): \(error, privacy: .public)")
        }
    }
}
