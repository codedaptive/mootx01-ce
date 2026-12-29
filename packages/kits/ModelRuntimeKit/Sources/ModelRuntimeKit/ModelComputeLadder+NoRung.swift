import Foundation

extension ModelComputeLadder {
    public struct NoRung: Error, Sendable, Equatable, CustomStringConvertible {
        public let reason: String

        public init(reason: String) {
            self.reason = reason
        }

        public var description: String { reason }
    }
}
