import Foundation

extension RecallStream {
    /// One page of recall results. `pageIndex` is zero-based;
    /// `isLast` is true only on the final page the iterator emits.
    public struct RecallPage: Sendable {
        public let rows: [Drawer]
        public let pageIndex: Int
        public let isLast: Bool
    }
}
