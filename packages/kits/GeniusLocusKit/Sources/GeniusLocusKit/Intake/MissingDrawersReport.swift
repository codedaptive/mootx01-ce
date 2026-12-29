/// What `enqueueMissingDrawers` found and queued.
///
/// `enqueued` can be lower than `missing` when a concurrent sweep or the
/// encode worker covered drawers between the sweep and a pass.
public struct MissingDrawersReport: Sendable, Equatable {
    /// Jobs the passes queued.
    public let enqueued: Int
    /// Size of the missing set the sweep found: drawers with content, no index
    /// state and no live encode job at sweep time.
    public let missing: Int

    /// Creates a report from the two counts.
    ///
    /// - Parameters:
    ///   - enqueued: Jobs the passes queued.
    ///   - missing: Size of the missing set the sweep found.
    public init(enqueued: Int, missing: Int) {
        self.enqueued = enqueued
        self.missing = missing
    }
}
