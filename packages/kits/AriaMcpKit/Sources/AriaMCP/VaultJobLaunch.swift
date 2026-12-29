// VaultJobLaunch.swift

import Foundation

/// Immediate receipt for an accepted asynchronous vault launch.  The UUID is
/// minted by `VaultJobRegistry`, not supplied by a caller, and remains the
/// only identity that can later be polled.
struct VaultJobLaunch: Sendable {
    let jobID: UUID
    let kind: JobKind
    let vaultPath: String
    let noteCount: Int?
    let scope: String?
}
