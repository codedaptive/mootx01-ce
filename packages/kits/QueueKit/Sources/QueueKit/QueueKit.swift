import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC, and the rest) live in
// SubstrateTypes, SubstrateKernel, and SubstrateML. The inventory is in
// docs/engineering/HARNESS_REFERENCE.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

public final class QueueKit: Sendable {
    public let backend: any QueueBackend
    public let root: URL?

    /// Rolling latency window for drain percentile telemetry, guarded by a
    /// lock (`QueueLatencyWindowBox`). Concurrent drain() calls on one
    /// QueueKit instance are legitimate — the encode worker and the discrete
    /// import worker drain their streams on the shared per-estate queue
    /// concurrently — so the window must be thread-safe.
    private let latencyWindow = QueueLatencyWindowBox()

    /// Estate tag for queue.* telemetry metrics. Set to the estate UUID string
    /// by the composition layer (e.g. GeniusLocusKit when mounting QueueKit for
    /// an estate). Defaults to "unknown" so telemetry fires even when not set —
    /// callers should wire this at mount time.
    /// nonisolated(unsafe): set once before any drain() calls, never written
    /// again during concurrent use.
    nonisolated(unsafe) public var estateTag: String = "unknown"

    public init(
        root: URL,
        hlcGenerator: HLCGenerator,
        claimGate: (any QueueClaimGate)? = nil
    ) throws {
        self.root = root
        let backend = try FilesystemBackend(
            root: root, hlcGenerator: hlcGenerator, claimGate: claimGate)
        self.backend = backend
        try Self.cleanStaleTmpFiles(root: root)
    }

    /// Mount an explicit backend. Used for PersistenceKitBackend and for
    /// tests.
    public init(backend: any QueueBackend, root: URL? = nil) {
        self.backend = backend
        self.root = root
    }

    // MARK: - The four public methods (SPEC B-1 to B-4)

    public func send(_ job: Job) async throws {
        try await backend.write(job)
    }

    /// Enqueue a batch of jobs in one pass — the bulk counterpart of `send`. Routes to
    /// the backend's `writeBatch`, which for the filesystem backend writes all
    /// files and fsyncs `new/` ONCE instead of per job. Used by the bulk reindex.
    @discardableResult
    public func send(batch jobs: [Job]) async throws -> Int {
        try await backend.writeBatch(jobs)
    }

    public func drain(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        try await reportedDrain(stream: nil, limit: limit)
    }

    public func drain(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] {
        try await reportedDrain(stream: stream, limit: limit)
    }

    private func reportedDrain(
        stream: StreamID?, limit: Int
    ) async throws -> [(job: Job, sessionID: SessionID)] {
        // SPEC I-8: sanctioned infrastructure clock read (drain telemetry timing).
        let start = Date().timeIntervalSince1970
        guard let result = try await claimPass(stream: stream, limit: limit) else { return [] }
        // SPEC I-8: sanctioned infrastructure clock read (drain telemetry timing).
        let now = Date().timeIntervalSince1970
        await reportQueueStats(
            backend: backend,
            drained: result,
            drainStart: start,
            now: now,
            estateTag: estateTag,
            window: latencyWindow
        )
        return result
    }

    private func claimPass(
        stream: StreamID?, limit: Int
    ) async throws -> [(job: Job, sessionID: SessionID)]? {
        if let gated = backend as? GatedClaimSource {
            return try await gated.claimIfOpen(stream: stream, limit: limit)
        }
        guard let stream else { return try await backend.drainAvailable(limit: limit) }
        return try await backend.drainAvailable(stream: stream, limit: limit)
    }

    public func watch(
        handler: @escaping @Sendable (Job, SessionID) async throws -> Void
    ) async throws {
        try await backend.watch(handler: handler)
    }
}
