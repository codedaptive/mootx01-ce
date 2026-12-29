import CorpusKit
import EideticLib
import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {
    /// The fact pass of an import tail whose drawer pass had nothing to do
    /// (no Corpus, or no drawer missing from it): every kg-fact still owed
    /// its two span vectors is encoded (`encodeOwedFactVectors`) on a
    /// DETACHED task, as the drawer backfill is, so the import still returns
    /// when its rows are durable. The fact pass needs the span encoder and
    /// the vector store, not the Corpus. A failure is logged; the facts stay
    /// owed for the span-encode duty. A cancelled pass, or one whose estate
    /// closed under it (`estateNotOpen`), is logged at info, not error.
    ///
    /// Like the drawer backfill, the pass opens a derived-rebuild span before
    /// this returns and closes it when it finishes, so `moot_rebuild_status`
    /// reports it. Its task is kept per estate in `factVectorPasses`, so it
    /// can be awaited (`factVectorPassTask(for:)`) and is cancelled by
    /// `close`. One pass runs per estate: a tail that arrives while one runs
    /// marks it to walk the debt once more before finishing, so facts filed
    /// by the later import are not missed behind the running cursor.
    internal func payOwedFactVectorsDetached(_ handle: EstateHandle, now: Date) {
        if factVectorPasses[handle] != nil {
            factVectorPasses[handle]?.rerun = true
            return
        }
        factVectorPassSerial &+= 1
        let serial = factVectorPassSerial
        let span = openDerivedRebuildSpan(handle)
        let task = Task.detached { [self] in
            repeat {
                do {
                    let facts = try await encodeOwedFactVectors(handle, now: now)
                    if facts > 0 {
                        GLKLog.kit.info(
                            "reindexMissingDeferred: \(facts, privacy: .public) facts given their span vectors for estate \(handle.estateUUID, privacy: .public)")
                    }
                } catch is CancellationError {
                    GLKLog.kit.info(
                        "reindexMissingDeferred: fact vector pass cancelled for estate \(handle.estateUUID, privacy: .public); the rest stays owed for the duty")
                } catch GeniusLocusKitError.estateNotOpen {
                    // The estate closed before (or while) this detached pass
                    // ran: a normal end, like cancellation, not a failure.
                    GLKLog.kit.info(
                        "reindexMissingDeferred: estate \(handle.estateUUID, privacy: .public) closed, fact vector pass stopped; the rest stays owed for the duty")
                } catch {
                    GLKLog.kit.error(
                        "reindexMissingDeferred: fact vector pass failed for estate \(handle.estateUUID, privacy: .public): \(error, privacy: .public)")
                }
            } while await factVectorPassShouldRerun(handle, serial: serial)
        }
        factVectorPasses[handle] = FactVectorPass(serial: serial, span: span, task: task, rerun: false)
    }

    /// Called by the detached fact pass after each walk. When another import
    /// tail asked for a pass meanwhile, clears the mark and returns true (walk
    /// again). Otherwise ends the pass: drops its entry and closes the span it
    /// opened, and returns false. A pass whose entry is gone or carries
    /// another serial (the estate was closed, and perhaps reopened) returns
    /// false and touches nothing: `close` already dropped its entry and span.
    private func factVectorPassShouldRerun(_ handle: EstateHandle, serial: UInt64) -> Bool {
        guard let pass = factVectorPasses[handle], pass.serial == serial else { return false }
        if pass.rerun, !pass.task.isCancelled {
            factVectorPasses[handle]?.rerun = false
            return true
        }
        factVectorPasses[handle] = nil
        closeDerivedRebuildSpan(handle, pass.span)
        return false
    }

    /// The running detached fact pass for `handle`, nil when none runs.
    /// Awaiting its `value` waits for the pass, reruns included, to finish.
    internal func factVectorPassTask(for handle: EstateHandle) -> Task<Void, Never>? {
        factVectorPasses[handle]?.task
    }
}
