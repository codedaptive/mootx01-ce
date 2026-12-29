// RelayHTTPTransport.swift — ConvergenceKitFederation
//
// Synchronous HTTP transport seam for HostedRelay. The synchronous contract
// lets HostedRelay.send and HostedRelay.drain satisfy the non-async Relay
// protocol while keeping the network path fully injectable for tests.
//
// This file holds the protocol; RelayHTTPRequest.swift and
// RelayHTTPResponse.swift hold the values it carries.
//
// Production implementation: URLSessionRelayHTTPTransport (DispatchSemaphore
// bridge over URLSession.dataTask).
// Test implementation: FakeRelayHTTPTransport (in-memory scripted responses,
// lives in the test target).

// MARK: - RelayHTTPTransport protocol

/// Injectable transport seam for HostedRelay.
///
/// Callers map HTTP-level errors (4xx, 5xx) to domain `SyncError` values.
/// The transport only throws on connection failure, timeout, or TLS error —
/// it never throws based on HTTP status codes.
///
/// Conformers:
/// - `URLSessionRelayHTTPTransport` (production): DispatchSemaphore bridge.
/// - `FakeRelayHTTPTransport` (tests): in-memory scripted responses.
public protocol RelayHTTPTransport: Sendable {
    /// Execute the request synchronously and return the response.
    /// Throws on network error (no response received).
    func execute(_ request: RelayHTTPRequest) throws -> RelayHTTPResponse
}
