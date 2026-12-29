#if os(macOS)
import Foundation

/// One step the gate liveness exit took, as the integration tests' recording effects see it.
enum GateLivenessEvent: Equatable {
    case log(String)
    case report(String)
    case remove(URL)
    case terminate(Int32)
}
#endif
