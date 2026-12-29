// MootProductIdentity+Settings+WriteError.swift — why a settings writer left config.json unchanged.

extension MootProductIdentity.Settings {

    public struct WriteError: Error, Equatable, Sendable, CustomStringConvertible {
        public let reason: String
        public init(_ reason: String) { self.reason = reason }
        public var description: String { reason }
    }
}
