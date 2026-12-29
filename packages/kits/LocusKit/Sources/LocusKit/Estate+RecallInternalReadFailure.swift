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
    /// Private carrier for a NAMED internal-read failure inside `liveRows`.
    /// Lets `liveRows` report exactly which read failed (room-fingerprints
    /// vs. room-drawer-read vs. the bounded scan) without widening the
    /// public `LocusKitError` surface — `recall` catches it and records the
    /// `stage` on the stream.
    struct RecallInternalReadFailure: Error {
        let stage: String
    }
}
