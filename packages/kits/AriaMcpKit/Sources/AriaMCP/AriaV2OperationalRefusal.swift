import AriaMCPWire
import ServingLib

/// A typed expected operational failure.  These project to MCP `isError:true`
/// and are distinct from malformed-protocol and invalid-argument JSON-RPC
/// errors.
public struct AriaV2OperationalRefusal: Sendable, Equatable {
    public let code: String
    public let message: String
    public let retryable: Bool
    public let recovery: JSONValue?
    /// The error's `data` member: for an `invalid_argument` refusal, the
    /// `AriaV2InvalidArgument` object naming the argument at fault.
    public let data: JSONValue?

    public init(
        code: String,
        message: String,
        retryable: Bool,
        recovery: JSONValue? = nil,
        data: JSONValue? = nil
    ) {
        self.code = code
        self.message = message
        self.retryable = retryable
        self.recovery = recovery
        self.data = data
    }
}
