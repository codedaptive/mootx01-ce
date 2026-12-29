import Foundation
import AriaMCPWire
import ServingLib

// MARK: - ReviewSurfaceReading  (the read seam under every builder)
//
// The builders depend on this narrow protocol, never on a concrete transport.
// Two reasons, and the first is structural:
//
//  1. The builders do not read through `DaemonController`. It lives in
//     Sources/MootProUI, which depends on MootGateway and never the reverse, and
//     the type is @MainActor and macOS-only, so a MootGateway-side module
//     reaching it would invert the package graph. The seam to the ARIA tool
//     surface is `MootToolCalling` (MootIntentCore), which `MootBridge` conforms
//     to. `MootToolCallingReviewReader` adapts it. Callers pass the bridge
//     they hold; the daemon vs embedded transport choice is MootBridge's, not the
//     Review module's.
//  2. Fixture testing. A stub conformance replays recorded tool responses, so
//     builder behaviour is verified without a live estate.
//
// Read verbs only, by construction: the protocol takes a tool NAME, but the only
// names the builders ever pass come from `ReviewSurface`, which contains no
// mutation verb.

/// The seam the four builders read the estate through.
public protocol ReviewSurfaceReading: Sendable {
    /// Invoke a read-only ARIA tool by its registered name.
    ///
    /// Conformances must not throw: a transport failure is reported as
    /// `ReviewToolResponse(text: <reason>, isError: true)` so a single dead
    /// surface degrades one section instead of failing the whole review.
    func call(_ surface: ReviewSurface, arguments: [String: JSONValue]) async -> ReviewToolResponse
}
