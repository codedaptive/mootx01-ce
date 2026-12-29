import Foundation
import MootProductIdentity
import SubstrateTypes
import OSLog
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

extension EstateBranch {
    /// Capture a drawer into this branch estate. The parent is untouched.
    ///
    /// - Parameter now: The caller's capture instant, used for the filed time
    ///   unless `frame.captureDate` is set. An explicit `eventTime` is preserved.
    func capture(_ frame: CaptureFrame, now: Date) async throws -> Drawer {
        try await branchEstate.capture(frame, now: now)
    }
}
