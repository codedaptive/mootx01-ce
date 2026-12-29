// QueueError.swift
//
// Error vocabulary per QUEUEKIT_SPEC § 6 (error model) and QUEUEKIT_INTERFACE § 4.

import Foundation

public enum QueueError: Error, Sendable {
    case directoryCreationFailed(path: String, underlying: Error)
    case writeFailed(underlying: Error)
    case renameFailed(from: String, to: String, underlying: Error)
    case decodingFailed(jobID: JobID, underlying: Error)
    case unknownTool(ToolName)
    case jobNotFound(JobID)
    case watcherFailed(underlying: Error)
    case staleTmpFile(path: String, age: TimeInterval)
    case backendUnavailable(detail: String)
    case invalidTerminalStatus(ObservationStatus)
    /// `awaitDrain(...)` exceeded its timeout with work still on either
    /// frontier. The depths are two fresh reads taken when the timeout fires,
    /// pending first then in-flight (the stream variant reads that stream's
    /// counts), so a caller can log how far the queue was from empty when it
    /// gave up (a non-zero `inFlight` points at a stalled drain worker; a
    /// non-zero `pending` at a worker that never claimed). The timeout decision
    /// itself was made on the outstanding count, not on these reads: if either
    /// read fails, its backend error is thrown instead of this case.
    case drainTimeout(pending: Int, inFlight: Int)
    /// A stream_id, job id, or other caller-supplied identifier contains
    /// a path separator (`/`, `\`), equals `.` or `..`, or contains an
    /// ASCII control character. Such identifiers can escape the queue root
    /// when used as filename components. Also, at write, a stream id and job
    /// id together longer than `QueueIdentifier.maxClaimIdentifierUTF8Bytes`
    /// UTF-8 bytes, or, at `acquireDrainLease`, a stream id longer than
    /// `QueueIdentifier.maxStreamIDUTF8Bytes`: its names could exceed NAME_MAX.
    case invalidIdentifier(id: String, reason: String)
    /// The completion stamp has no representable successor: the generator's
    /// last stamp is physical Int64.max with logical Int32.max (R-295).
    /// Thrown by `FilesystemBackend` `complete` and `completeBatch` before
    /// anything is written for that job. Permanent for that generator: every
    /// later completion refuses the same way.
    case counterExhausted
}
