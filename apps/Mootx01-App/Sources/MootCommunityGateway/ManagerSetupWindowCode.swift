/// The setup code the daemon returns when it opens the manager setup window.
///
/// The value is shown to the user on screen only; it is never logged or stored
/// (R-332). `description`, `debugDescription` and reflection are redacted, so
/// string interpolation, `dump` and mirrors never reveal it.
public struct ManagerSetupWindowCode: Sendable, Equatable, CustomStringConvertible,
    CustomDebugStringConvertible, CustomReflectable {
    /// The code to show the user.
    public let value: String

    /// Wrap a setup code returned by the daemon.
    public init(_ value: String) {
        self.value = value
    }

    /// A redacted description that never contains the code.
    public var description: String { "ManagerSetupWindowCode(<redacted>)" }

    /// A redacted debug description that never contains the code.
    public var debugDescription: String { description }

    /// A mirror with no children, so reflection never reaches the code.
    public var customMirror: Mirror { Mirror(self, children: [:]) }
}
