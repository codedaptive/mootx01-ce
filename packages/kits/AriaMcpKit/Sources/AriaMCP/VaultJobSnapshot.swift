// VaultJobSnapshot.swift

import Foundation

/// Typed lower-layer view of a vault job.  The v2 structured provider reads
/// this value and never reconstructs lifecycle state from a rendered job response.
struct VaultJobSnapshot: Sendable {
    enum State: Sendable {
        case running(progress: (processed: Int, total: Int)?)
        case imported(ImportResult)
        case exported(ExportResult)
        case failed(String)
    }

    let jobID: UUID
    let kind: JobKind
    let vaultPath: String
    let elapsedSeconds: TimeInterval
    let state: State
}
