import AriaMCPWire

// VaultJobRegistry.swift
//
// Actor-based registry of in-process vault import and export jobs.
// Held by the selected v2 data-mobility provider so vault operations can
// return a job_id immediately and later inspect the same lifecycle record.
//
// Jobs are retained for the process lifetime with no TTL eviction.

import Foundation
import ServingLib

// MARK: - Registry

/// Actor-isolated in-process registry for vault import and export jobs.
///
/// A single instance is held by `ToolDispatcher` for the process lifetime.
/// The selected v2 data-mobility provider uses one registry for async vault
/// launches and job inspection. Actor isolation makes
/// all mutations and reads thread-safe without additional locking.
actor VaultJobRegistry {

    private var jobs: [String: VaultJob] = [:]

    /// Atomically check the concurrent-job cap and, if capacity allows, register
    /// a new job in the `running` state.
    ///
    /// The count check and the insert run in one actor turn, so no concurrent
    /// call can pass the cap check between them and exceed the cap.
    ///
    /// - Parameters:
    ///   - kind: `.import` or `.export`.
    ///   - vaultPath: the filesystem path the new job will work on.
    ///   - maxJobs: the concurrent-job cap to enforce.
    /// - Returns: the new job's UUID string (caller does not generate it).
    /// - Throws: `JSONRPCError(code: .invalidParams, ...)` when already at cap.
    func checkAndRegister(kind: JobKind, vaultPath: String, maxJobs: Int) throws -> String {
        let running = jobs.values.filter { $0.status == .running }.count
        guard running < maxJobs else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "too many vault jobs running (\(running)); wait for one to complete before starting another (max \(maxJobs))"
            )
        }
        let jobID = UUID().uuidString
        jobs[jobID] = VaultJob(
            jobID: jobID,
            kind: kind,
            vaultPath: vaultPath,
            startedAt: Date(),
            status: .running
        )
        return jobID
    }

    /// Transition a job to `complete` and attach its result payload.
    ///
    /// - Parameters:
    ///   - jobID: the UUID string that was passed to `register`.
    ///   - result: the import or export outcome.
    func complete(jobID: String, result: JobResult) {
        guard var job = jobs[jobID] else { return }
        job.status = .complete
        job.result = result
        jobs[jobID] = job
    }

    /// Transition a job to `failed` and attach a human-readable error description.
    ///
    /// - Parameters:
    ///   - jobID: the UUID string that was passed to `register`.
    ///   - errorMsg: description of the error for the MCP client.
    func fail(jobID: String, errorMsg: String) {
        guard var job = jobs[jobID] else { return }
        job.status = .failed
        job.errorMessage = errorMsg
        jobs[jobID] = job
    }

    /// Update the progress snapshot for a running job.
    ///
    /// Called from the `VaultProgress` closure passed into import/export bridge
    /// methods. Actor isolation serializes writes automatically — callers outside
    /// the actor use `await capturedRegistry.updateProgress(...)` at the call site;
    /// no explicit `async` keyword is needed on the method declaration.
    ///
    /// - Parameters:
    ///   - jobID: the UUID string that was passed to `register`.
    ///   - processed: notes processed so far.
    ///   - total: total notes in the operation.
    func updateProgress(jobID: String, processed: Int, total: Int) {
        guard var job = jobs[jobID] else { return }
        job.latestProgress = (processed: processed, total: total)
        jobs[jobID] = job
    }

    /// Return the job for `id`, or `nil` when no such job is registered.
    func job(for id: String) -> VaultJob? {
        jobs[id]
    }

    /// Returns the lifecycle state as typed data at one observation instant.
    /// Unknown/non-UUID ids have no snapshot; registry keys are locally minted
    /// UUID strings by `checkAndRegister`.
    func snapshot(for id: UUID, now: Date = Date()) -> VaultJobSnapshot? {
        guard let job = jobs[id.uuidString] else { return nil }
        let state: VaultJobSnapshot.State
        switch job.status {
        case .running:
            state = .running(progress: job.latestProgress)
        case .complete:
            switch job.result {
            case .imported(let result): state = .imported(result)
            case .exported(let result): state = .exported(result)
            case nil: state = .failed("complete but no result recorded — unexpected state")
            }
        case .failed:
            state = .failed(job.errorMessage ?? "(unknown error)")
        }
        return VaultJobSnapshot(
            jobID: id,
            kind: job.kind,
            vaultPath: job.vaultPath,
            elapsedSeconds: now.timeIntervalSince(job.startedAt),
            state: state)
    }

}
