import Foundation

extension BridgeServer {
    /// Maximum client-frame bytes before LF, including any CR; exactly the cap is accepted.
    static let clientFrameMaxBytes = 4 * 1024 * 1024

    /// A bounded read either supplies a complete frame or reports one discarded oversized line.
    enum ClientLine: Equatable, Sendable {
        case line(Data)
        case overCap
    }
}
