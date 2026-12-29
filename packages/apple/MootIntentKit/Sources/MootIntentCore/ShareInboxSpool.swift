import Foundation
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif
import MootProductIdentity
import QueueKit
import SubstrateTypes   // HLCGenerator

// MARK: - ShareInboxSpool  (Share Extension ↔ host handoff)
// Kept whole past 150 lines (small-files rule 3): enqueue and drain use the private backend, and drain the capture-marker helpers, so a split would widen their access.
//
// The Share Extension runs in its own process. One estate has one owning
// host, so the extension must never open the estate. It spools each shared
// item, and the host app drains the spool through CaptureSink using its live
// MootToolCalling caller (launch, foregrounding, and the mining tick are the
// drain moments).
//
// Durability is QueueKit's FilesystemBackend (a POSIX maildir: atomic
// write-then-rename, fsync, crash-recovery of stale tmp/ on open, oldest-
// first claim). This spool is a thin app-specific layer over it (the
// app-group container, the SharedItem payload, and the CaptureSink drain),
// not a re-rolled queue. QueueKit is safe to link into the Share Extension:
// its weight is the PersistenceKit protocol target, with MootProductIdentity,
// SubstrateTypes and IntellectusLib beneath it; none of them includes SQLCipher
// or can open the estate.
//
// Drain semantics via QueueKit: claim (drain) → capture → record a capture
// marker → complete(.done). A payload that will not decode is retired as
// complete(.blocked) — preserved in the backend's done store for diagnosis,
// never retried. A capture that FAILS (estate locked, substrate refusal) is
// left in-flight; the next drain reclaims it and retries. An item whose capture
// succeeded and whose marker was written keeps that marker when its completion
// fails, so the next drain completes it without capturing it again.
//
// Capture invariant: an item is captured at most once. The marker write is
// best-effort, so the next drain captures an item again in two cases: the
// process dies after the capture returns and before the marker is written, or
// the marker write fails and the completion then also fails.

public struct ShareInboxSpool: Sendable {

    /// The queue root directory (QueueKit owns the maildir layout beneath it).
    public let directory: URL

    /// The app group the host and the host's share extension join. This is the
    /// identifier MootProductIdentity names; the host's app-group entitlement must
    /// list the same value, or `groupSpool()` throws `groupContainerUnavailable`.
    public static let appGroupID = MootProductIdentity.Apple.appGroup

    /// One stream for the whole share inbox (a single ordered lane).
    private static let stream = StreamID(rawValue: "share-inbox")

    /// What one drain pass did: how many items this pass completed into the estate,
    /// counting an item an earlier pass captured whose completion this pass recorded,
    /// and how many remain spooled. A remaining item is one whose capture failed or
    /// whose completion could not be recorded; the next drain retries it.
    public struct DrainOutcome: Sendable, Equatable {
        public let captured: Int
        public let remaining: Int
    }

    // Uses FilesystemBackend directly, not the QueueKit facade: the facade's
    // stream-scoped reclaimInFlight is a no-op for the FS backend, while the
    // backend's no-arg reclaimInFlight() returns every in-flight ("cur/") item
    // to claimable. That is the per-drain retry the share inbox needs.
    private let backend: FilesystemBackend

    /// The one generator that stamps this spool's shares (`enqueue`).
    let clock: ShareStampClock

    /// Open (creating if needed) a spool rooted at an explicit directory.
    /// Tests use temp directories; production uses `groupSpool()`.
    public init(directory: URL) throws {
        try self.init(directory: directory, generator: HLCGenerator(nodeID: 0))
    }

    /// Opens the spool with `generator` as its share clock, so tests can start
    /// the clock in any state.
    init(directory: URL, generator: HLCGenerator) throws {
        self.directory = directory
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        // nodeID 0: a single-device inbox needs ordering, not cross-node HLC
        // uniqueness. The share clock and the backend's own generator (which
        // stamps completions) are both built at this node id.
        self.backend = try FilesystemBackend(root: directory, hlcGenerator: HLCGenerator(nodeID: 0))
        self.clock = ShareStampClock(generator: generator)
    }

    /// The production spool in the app-group container. Fails explicitly
    /// (never a silent no-op) when the group container is unavailable —
    /// e.g. a build whose entitlements omit the group.
    public static func groupSpool() throws -> ShareInboxSpool {
        guard let container = FileManager.default.containerURL(
            forSecurityApplicationGroupIdentifier: appGroupID) else {
            throw SpoolError.groupContainerUnavailable(appGroupID)
        }
        return try ShareInboxSpool(
            directory: container.appendingPathComponent("ShareInbox", isDirectory: true))
    }

    // MARK: extension side

    /// Spool one shared item, stamped by the spool's one clock at the current
    /// wall time. Called from the Share Extension process; must not touch the
    /// estate. QueueKit's write is atomic (write-then-rename), so a concurrent
    /// drain never claims a half-written item. The stamp sorts after every
    /// pending share, across launches, processes and a clock step back
    /// (`enqueue(_:now:)` says how). When the clock refuses a stamp it throws
    /// `SpoolError.shareNotStamped`; when the newest pending stamp cannot be
    /// read it throws QueueKit's error. Either way it spools nothing.
    public func enqueue(_ item: CaptureSink.SharedItem) async throws {
        try await enqueue(item, now: EpochMillis.from(Date()))
    }

    /// The body of `enqueue(_:)` with the wall-clock time passed in, so tests
    /// can drive the clock. Under the spool directory's lock it reads the
    /// newest pending submittedAt (new/, claim/ and cur/), takes it into the
    /// clock, stamps and writes, so the stamp sorts after every pending job and
    /// no other enqueuer can seed from the same pending set. A refused stamp
    /// throws `SpoolError.shareNotStamped`; a failed seed read throws QueueKit's
    /// `backendUnavailable` before any stamp. Neither spools anything or moves
    /// the clock.
    func enqueue(_ item: CaptureSink.SharedItem, now: Int64) async throws {
        let data = try JSONEncoder().encode(item)
        try await SpoolDirectoryLock.withLock(on: directory) {
            let seed = try await backend.newestSubmittedAt(stream: Self.stream)
            let stamp: HLC
            do {
                stamp = try clock.stamp(seed: seed, now: now)
            } catch let error as HLCError {
                throw SpoolError.shareNotStamped(error)
            }
            try await backend.write(
                Job(id: .generate(), streamID: Self.stream, submittedAt: stamp, payload: data))
        }
    }

    // MARK: capture markers

    /// The directory of per-item capture markers: a sibling of the QueueKit root,
    /// not a child of it. QueueKit owns the maildir layout beneath `directory` and
    /// scans only its own subdirectories, so the backend never sees this one, and
    /// the root stays a pure maildir. The name follows the root so each spool has
    /// its own marker directory.
    private var captureMarkerDirectory: URL {
        directory.deletingLastPathComponent()
            .appendingPathComponent(directory.lastPathComponent + "-captured", isDirectory: true)
    }

    /// Where the marker for `id` lives. A job id is unique, so there is one marker per item.
    private func captureMarkerURL(for id: JobID) -> URL {
        captureMarkerDirectory.appendingPathComponent(id.rawValue + ".captured")
    }

    /// True when an earlier drain captured `id` and then failed to record its completion.
    private func isCaptured(_ id: JobID) -> Bool {
        FileManager.default.fileExists(atPath: captureMarkerURL(for: id).path)
    }

    /// Records that `id`'s capture reached the estate. The marker is durable before
    /// this returns: the file is fsynced, then its directory, so the entry survives
    /// a crash. When this call creates the marker directory, that directory's parent
    /// is fsynced too, because the new directory's own entry lives there. The marker
    /// carries no payload; its existence is the record.
    private func recordCapture(_ id: JobID) throws {
        let markerDirectoryExisted = FileManager.default.fileExists(
            atPath: captureMarkerDirectory.path)
        try FileManager.default.createDirectory(
            at: captureMarkerDirectory, withIntermediateDirectories: true)
        if !markerDirectoryExisted {
            try Self.syncDirectory(captureMarkerDirectory.deletingLastPathComponent())
        }
        try Self.createSyncedFile(at: captureMarkerURL(for: id))
        try Self.syncDirectory(captureMarkerDirectory)
    }

    /// Removes `id`'s marker once its completion is recorded. Best-effort: a marker
    /// that survives is only a leftover file. Job ids are unique and a completed job
    /// is never claimed again, so a leftover marker cannot suppress a later capture.
    private func clearCapture(_ id: JobID) {
        try? FileManager.default.removeItem(at: captureMarkerURL(for: id))
    }

    /// Creates an empty file at `url` and fsyncs it.
    private static func createSyncedFile(at url: URL) throws {
        let fd = open(url.path, O_WRONLY | O_CREAT | O_TRUNC, 0o644)
        guard fd >= 0 else { throw posixError() }
        defer { close(fd) }
        guard fsync(fd) == 0 else { throw posixError() }
    }

    /// fsyncs a directory, so a newly created entry in it is durable.
    private static func syncDirectory(_ url: URL) throws {
        let fd = open(url.path, O_RDONLY)
        guard fd >= 0 else { throw posixError() }
        defer { close(fd) }
        guard fsync(fd) == 0 else { throw posixError() }
    }

    /// The POSIX error the failed call left in `errno`, as a Foundation error.
    private static func posixError() -> POSIXError {
        POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO)
    }

    // MARK: host side

    /// Drain every spooled item into the estate via CaptureSink, oldest
    /// first. Undecodable payloads are retired (.blocked, kept for diagnosis);
    /// captures that fail are left in-flight and retried on the next drain.
    public func drain(using caller: any MootToolCalling) async -> DrainOutcome {
        let sink = CaptureSink()
        var captured = 0
        var remaining = 0
        do {
            // Recover items left in-flight by a previous failed drain first.
            // The reclaim moves jobs from claim/ and cur/ back to new/, the
            // only backward move the spool makes, and an enqueue's seed read
            // (new/, then claim/, then cur/) can miss a job moving backward,
            // so the reclaim holds the enqueue's directory lock. The captures
            // below stay outside it. A failed lock or reclaim is ignored.
            _ = try? await SpoolDirectoryLock.withLock(on: directory) {
                try await backend.reclaimInFlight()
            }
            // Loop until nothing is claimable. A failed capture stays in-flight,
            // not claimable, so the loop cannot re-claim it within this drain.
            while true {
                let claimed = try await backend.drainAvailable(limit: QueueClaim.defaultBatchLimit)
                if claimed.isEmpty { break }
                for (job, _) in claimed {
                    guard let item = try? JSONDecoder().decode(
                        CaptureSink.SharedItem.self, from: job.payload) else {
                        // Undecodable: retire it (kept in the backend's done store),
                        // never retried, never fatal.
                        try? await backend.complete(job.id, status: .blocked, artifacts: [])
                        continue
                    }
                    do {
                        // A marker means an earlier drain captured this item and failed
                        // only to record its completion. Capturing it again would file it
                        // twice, so only the completion is retried.
                        if !isCaptured(job.id) {
                            _ = try await sink.capture(item, using: caller)
                            // Best-effort, and not fatal: when the marker cannot be written
                            // the completion below still runs. The case this leaves open is
                            // a marker write that fails followed by a completion that fails,
                            // which lets the next drain capture the item again. A crash
                            // between the capture and this write has the same effect.
                            try? recordCapture(job.id)
                        }
                        try await backend.complete(job.id, status: .done, artifacts: [])
                        clearCapture(job.id)
                        captured += 1
                    } catch {
                        // Capture or completion failed, and the item stays spooled. An item
                        // whose capture failed is captured on the next drain. An item whose
                        // capture succeeded and whose marker was written finds that marker
                        // on the next drain and is completed without a second capture.
                        remaining += 1
                    }
                }
            }
        } catch {
            // A failed claim (`drainAvailable`) ends this pass. Captures already
            // made stay made, and unclaimed items stay spooled. A failed lock or
            // reclaim is ignored (`try?` above), so earlier in-flight items wait
            // for a later drain's reclaim.
        }
        return DrainOutcome(captured: captured, remaining: remaining)
    }
}
