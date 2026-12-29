import Foundation

/// Worker threads for a production bulk build: every active core.
///
/// Only speed depends on this value. `buildBulk` produces the identical graph
/// at any thread count (see its determinism argument).
public func hnswDefaultBuildThreads() -> Int {
    max(1, ProcessInfo.processInfo.activeProcessorCount)
}
