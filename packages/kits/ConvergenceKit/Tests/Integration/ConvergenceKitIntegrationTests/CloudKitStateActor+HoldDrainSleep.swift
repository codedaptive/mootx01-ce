import Foundation
@testable import ConvergenceKitCloudKit

extension CloudKitStateActor {
    /// Makes the drain debouncer's sleep wait on a stream that never yields, until the sleeping task is
    /// cancelled, then throw CancellationError. A debouncer armed afterwards therefore never pushes on its own.
    func holdDrainSleep() {
        _drainSleep = { _ in
            let (stream, continuation) = AsyncStream<Void>.makeStream()
            defer { continuation.finish() }
            for await _ in stream {}
            throw CancellationError()
        }
    }
}
