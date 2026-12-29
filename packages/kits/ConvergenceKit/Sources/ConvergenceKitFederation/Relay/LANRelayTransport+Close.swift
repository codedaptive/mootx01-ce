// LANRelayTransport+Close.swift — ConvergenceKitFederation
//
// The default no-op close() for LANRelayTransport conformers.

/// Default no-op `close()` so existing `LANRelayTransport` conformers (including
/// `FakeLANRelayTransport` used in conformance tests) do not need to implement it
/// unless they want to verify session-end channel-close semantics.
public extension LANRelayTransport {
    func close() { }
}
