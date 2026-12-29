/// The code a manager setup window issues. `description` and `debugDescription`
/// are redacted and the mirror has no children, so string interpolation,
/// `String(describing:)`, `String(reflecting:)`, `Mirror` and `dump()` never
/// show the value; only reading `value` does.
public struct ManagerSetupCode: Sendable, Equatable, CustomStringConvertible, CustomDebugStringConvertible,
    CustomReflectable {
    /// The code itself. The first-party lane writes it only into the sealed
    /// response body, never to a log.
    public let value: String

    public init(_ value: String) {
        self.value = value
    }

    public var description: String { "ManagerSetupCode(<redacted>)" }
    public var debugDescription: String { "ManagerSetupCode(<redacted>)" }
    public var customMirror: Mirror { Mirror(self, children: []) }
}
