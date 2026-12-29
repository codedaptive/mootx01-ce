#if os(macOS)
import Foundation

/// The fields of the last-exit report line the integration tests decode and check.
struct GateLivenessReport: Decodable {
    let mode: String
    let moduleDigest: String
    let outcome: String
    let reason: String
}
#endif
