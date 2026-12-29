/// Binds the loopback listener and reads the bound address back. Tests
/// inject fakes; the real conformer belongs to the resident service.
public protocol BindAuthority: Sendable {
    /// Bind and return the `getsockname(2)` readback.
    func bindLoopback() async throws -> BindProof
}
