/// Bind readback proof: what `getsockname(2)` reported AFTER the listener was
/// bound. Publication compares this against the exact contracted endpoint;
/// intent to bind is not a bind.
public struct BindProof: Sendable, Equatable {
    /// The literal bound host, e.g. `"127.0.0.1"`.
    public let host: String
    /// The bound port.
    public let port: UInt16

    public init(host: String, port: UInt16) {
        self.host = host
        self.port = port
    }
}
