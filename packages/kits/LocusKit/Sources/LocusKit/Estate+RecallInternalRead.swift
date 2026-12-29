import Foundation

extension Estate {

    /// Identifies which internal read in `recall`/`liveRows` a forced
    /// fault should target. Each case maps 1:1 to a degraded-stage string
    /// so a force-test can drive each internal-read failure path
    /// independently and assert the precise stage the stream surfaces.
    public enum RecallInternalRead: Sendable, Equatable {
        /// The bounded corpus scan (`store.allDrawers`) — non-pruning path.
        case liveRows
        /// The room-fingerprint enumeration (`containerFP.roomLevelEntries`)
        /// — fingerprint-pruning path.
        case roomFingerprints
        /// A surviving room's drawer read (`store.drawersIn(wing:room:)`)
        /// — fingerprint-pruning path.
        case roomDrawerRead
        /// `BitmapEvaluator.evaluate`.
        case bitmapEval
        /// The opt-in recall-trace WRITE (`store.insertRecallTraces`). Unlike
        /// the read variants, this fault fires AFTER reads + eval succeed, so a
        /// forced `.traceWrite` yields a populated result WITH the
        /// `recall.trace_write_failed` stage — proving recall stays non-throwing
        /// while a lost trace is observable.
        case traceWrite
    }

    /// Arm the `_testForceInternalReadError` seam. TEST-ONLY.
    func _setTestForceInternalReadError(_ read: RecallInternalRead?) {
        _testForceInternalReadError = read
    }
}
