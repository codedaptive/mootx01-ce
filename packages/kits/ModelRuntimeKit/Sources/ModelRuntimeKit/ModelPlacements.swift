import Foundation

public final class ModelPlacements: @unchecked Sendable {
    /// The process's record.
    public static let shared = ModelPlacements()

    /// Unsent placements kept at most. Only a worker child drains them; in a
    /// parent nothing does, so the queue is bounded rather than growing with
    /// every reload of an idle-unloaded model over the daemon's life.
    static let unsentLimit = 64

    private let lock = NSLock()
    private var latest: [MootAIChildKey: ModelPlacement] = [:]
    private var unsent: [ModelPlacement] = []

    /// An empty record.
    public init() {}

    public func record(_ placement: ModelPlacement, startUnit: ModelComputeUnit? = nil) {
        lock.withLock {
            latest[MootAIChildKey(model: placement.model, startUnit: startUnit)] = placement
            unsent.append(placement)
            if unsent.count > Self.unsentLimit { unsent.removeFirst(unsent.count - Self.unsentLimit) }
        }
        Self.capture?.append(placement)
    }

    public func all() -> [ModelPlacement] {
        lock.withLock { latest.keys.sorted().compactMap { latest[$0] } }
    }

    /// The placements recorded since the last call, oldest first, and none
    /// after: what a worker child sends with its next response.
    public func takeUnsent() -> [ModelPlacement] {
        lock.withLock {
            defer { unsent.removeAll() }
            return unsent
        }
    }
}
