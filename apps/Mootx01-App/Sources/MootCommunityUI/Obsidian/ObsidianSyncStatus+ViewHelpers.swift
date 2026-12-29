import Foundation

// MARK: - ObsidianSyncStatus view helpers

extension ObsidianSyncStatus {
    /// True when the status is `.idle`. Used by the view to suppress the
    /// model-level checkpoint footer in the idle case (the idle associated value
    /// already shows it, and showing both would be a duplicate).
    var isIdle: Bool {
        if case .idle = self { return true }
        return false
    }
}
