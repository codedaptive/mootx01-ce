import Foundation

extension BridgeServer {
    /// Monotonic elapsed seconds since a start mark.
    static func elapsedSeconds(since start: DispatchTime) -> Double {
        Double(DispatchTime.now().uptimeNanoseconds - start.uptimeNanoseconds) / 1_000_000_000
    }
}
