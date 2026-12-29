import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension ShapedRecall {
    /// Recipe input: the query, the preset name, the orthogonal filter, and the
    /// result cap.
    public struct Input: Sendable {
        /// The search query text — drives BM25 + vector recall.
        public let query: String
        /// The RecallShape preset name from `RecallShape.presetNames`. An unknown
        /// name runs unsteered as `balanced`. Callers that need strict validation
        /// (e.g. the ARIA tool surface) check `RecallShape.presetNames.contains(_:)`
        /// and reject unknown names at the boundary. The recipe does not throw on
        /// a bad name.
        public let preset: String
        /// The recall filter chain entry (the orthogonal ADJECTIVE constraint).
        /// Independent of the preset: the filter FILTERS, the preset RANKS.
        public let filter: LocusKit.Filter
        /// How many ranked matches to return.
        public let limit: Int
        /// Caller-supplied timestamp. The preset path recalls at it
        /// (`recall(_:_:now:)`), and so does `runAssisted`'s balanced preset
        /// recall; the session_hybrid path forwards it to
        /// `NeuronKit.hybridRecall(now:)`, which stamps the recall telemetry.
        /// The explicit-signal path (`kit.querySignal`) and `runAssisted`'s
        /// `querySignal` reads cannot consume it, because the Swift GLK
        /// `querySignal` takes no caller clock. It is required on every path so
        /// the call shape mirrors the Rust `shaped_recall::run`, which always
        /// takes `now`.
        public let now: Date
        /// Optional per-call candidate-pool depth override, clamped to
        /// `[RecallShape.frontierKFloor, RecallShape.frontierKCeiling]` (`[64, 256]`)
        /// by the GLK recall engine. It takes precedence over the shape's own
        /// `frontierK` and over the engine formula `min(max(limit × 4, 64), 256)`.
        /// Nil defers to the shape or the engine formula. The value is passed to
        /// `GLKRecallRequest.frontierK`.
        ///
        /// Not applied to the session_hybrid path, which builds its own recall
        /// request through NeuronKit.hybridRecall.
        public let frontierK: Int?
        /// Explicit selection bypasses every preset-driven recall stage.
        public let signal: SignalSelector?
        public let mode: String?

        public init(
            query: String,
            preset: String,
            filter: LocusKit.Filter,
            limit: Int,
            now: Date,
            frontierK: Int? = nil
        ) {
            self.query = query
            self.preset = preset
            self.filter = filter
            self.limit = limit
            self.now = now
            self.frontierK = frontierK
            self.signal = nil
            self.mode = nil
        }

        /// Independent selection has no preset and requires its mode explicitly.
        public init(query: String, signal: SignalSelector, mode: String,
                    filter: LocusKit.Filter, limit: Int, now: Date,
                    frontierK: Int? = nil) {
            self.query = query
            self.preset = ""
            self.filter = filter
            self.limit = limit
            self.now = now
            self.frontierK = frontierK
            self.signal = signal
            self.mode = mode
        }
    }
}
