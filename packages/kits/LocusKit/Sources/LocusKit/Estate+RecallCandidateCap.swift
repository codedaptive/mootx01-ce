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
    /// Maximum candidate rows materialised from the estate per recall call.
    ///
    /// The GLK RecallDirector drains up to `frontierK = min(max(limit*4,64),256)`
    /// rows from the stream before scoring/MMR. The unscoped scan reads the
    /// newest rows by (eventTime DESC, content DESC, id DESC) in a window of
    /// `scanBound` rows (at least this cap), doubling the window until it holds
    /// `scanBound` rows the filter chain admits or the estate is exhausted
    /// (spec B-11). This keeps the locus lane at O(window) rather than
    /// O(N_estate) in storage I/O and trace writes for frames most rows satisfy.
    static let recallCandidateCap = 256
}
