// VaultJob.swift

import Foundation

/// One vault job record stored in the registry.
struct VaultJob: Sendable {
    let jobID: String
    let kind: JobKind
    let vaultPath: String
    /// Wall-clock time the job was registered. Used to compute elapsed_s
    /// in moot_vault_job responses. Date() is correct here — start time
    /// is a real-time measurement (not a deterministic computation), the
    /// same precedent as VaultTools sampling Date() for manifests.
    let startedAt: Date
    var status: JobStatus
    var result: JobResult?
    var errorMessage: String?
    /// Most recent (processed, total) snapshot from the VaultProgress closure.
    /// Nil until the first progress callback fires. Surfaced by moot_vault_job
    /// while the job is running so callers can observe incremental progress.
    var latestProgress: (processed: Int, total: Int)?
}
