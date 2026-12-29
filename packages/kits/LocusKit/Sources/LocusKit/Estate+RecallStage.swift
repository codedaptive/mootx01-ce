import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public extension Estate {
    /// Stable stage identifiers for recall internal-read failures.
    /// Stage identifiers, byte-identical across both ports; centralised so they
    /// match `RecallStream.degradedStages`' documented vocabulary.
    enum RecallStage {
        static let liveRowsReadFailed = "locus.liveRows.readFailed"
        static let roomFingerprintsReadFailed = "locus.roomFingerprints.readFailed"
        static let roomDrawerReadFailed = "locus.roomDrawerRead.readFailed"
        static let bitmapEvalFailed = "locus.bitmapEval.failed"
        /// The opt-in recall-trace WRITE (`store.insertRecallTraces`) failed.
        /// recall stays non-throwing and STILL returns its rows — the lost
        /// trace is surfaced here so the reward sweep's missing input is
        /// observable rather than silent. Distinct namespace (`recall.`, not
        /// `locus.`) because this is a write-side reward-path fault, not an
        /// internal-read failure that emptied the result.
        static let traceWriteFailed = "recall.trace_write_failed"
    }
}
