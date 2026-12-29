import Foundation

/// One capture scope's placements (`ModelPlacements.capturing`). Child tasks
/// inherit the scope, so appends can come from several threads at once; the
/// lock serializes them.
final class PlacementCapture: @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [ModelPlacement] = []

    /// The placements appended so far, oldest first.
    var placements: [ModelPlacement] { lock.withLock { recorded } }

    func append(_ placement: ModelPlacement) {
        lock.withLock { recorded.append(placement) }
    }

    func append(contentsOf placements: [ModelPlacement]) {
        lock.withLock { recorded.append(contentsOf: placements) }
    }
}
