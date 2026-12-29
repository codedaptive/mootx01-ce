// macOS-only, with HTTPTransport, its one user: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no daemon to reach.
#if os(macOS)
import Foundation

/// One raw response from the exact authenticated loopback endpoint.
struct BoundedLoopbackResponse: Sendable {
    let status: Int
    let contentType: String
    let headers: [String: String]
    let body: Data
}

#endif // os(macOS)
