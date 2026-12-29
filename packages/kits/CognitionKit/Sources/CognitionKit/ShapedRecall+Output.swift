import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension ShapedRecall {
    /// Recipe output: the ranked matches (the `PreciseMatch` shape — id/room/
    /// content/score — shared with `PreciseRecall` so the ARIA surface serializes
    /// both identically) and the resolved preset name actually applied.
    public struct Output: Sendable {
        /// Up to `limit` matches, in the fused rank order the shaped recall
        /// produced.
        public let matches: [PreciseMatch]
        /// The preset name that was applied. Echoes `Input.preset` so a caller can
        /// confirm which shape ran (e.g. logging "balanced" when an unknown name
        /// degraded).
        public let appliedPreset: String
        /// Selected-signal output. Nil for preset calls.
        public let selectedSignalResult: SignalReadResult?
        public let readReceipt: SignalReadReceipt?

        public init(matches: [PreciseMatch], appliedPreset: String,
                    selectedSignalResult: SignalReadResult? = nil,
                    readReceipt: SignalReadReceipt? = nil) {
            self.matches = matches
            self.appliedPreset = appliedPreset
            self.selectedSignalResult = selectedSignalResult
            self.readReceipt = readReceipt
        }
    }
}
