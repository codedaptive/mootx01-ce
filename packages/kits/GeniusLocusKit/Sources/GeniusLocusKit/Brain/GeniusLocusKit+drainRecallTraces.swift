import Foundation
import QueueKit

internal extension GeniusLocusKit {
    /// Write every queued `recall-trace` job of `handle` before a reader
    /// reads `recall_trace`, so the traces of every recall that replied
    /// before the read count (GENIUSLOCUSKIT_SPEC "Reward traces leave the
    /// reply path": queued traces count as written).
    ///
    /// Ungated: the reader may itself hold a foreground ticket
    /// (`markRecallUsed` arrives through ARIA). A frozen handle drains
    /// nothing. Jobs that cannot be written stay queued and are logged; the
    /// reader then reads what is there.
    ///
    /// - Parameter handle: The estate about to be read.
    /// - Returns: The drain's counts.
    @discardableResult
    func drainRecallTraces(_ handle: EstateHandle) async -> RecallTraceWriteReport {
        let report = await writeRecallTraceJobs(handle, gate: nil)
        if report.jobsHeld > 0 {
            GLKLog.kit.error(
                "RecallTraceWriter: reader drain left \(report.jobsHeld, privacy: .public) jobs queued (estate \(handle.estateUUID, privacy: .public))")
        }
        return report
    }
}
