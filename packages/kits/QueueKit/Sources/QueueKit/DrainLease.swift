// DrainLease.swift
// Kept whole past 150 lines: its members use the private lease directory and temp prefixes, read(), write(now:) and sweepStaleTemps().
//
// A stream-keyed, heartbeat-TTL drain lease for QueueKit.
//
// Many processes can open the same durable estate and each can start its own
// drain worker for a given queue stream. This lease guarantees exactly ONE
// drainer per (estate, stream) pair runs at a time, while two DIFFERENT streams
// can each hold their own lease simultaneously — enabling the encode drainer
// and the dreaming drainer to run concurrently without blocking each other.
//
// The lease file is keyed by stream: `<dir>/<stream>.drain.lease`, so streams
// are fully independent — both can be acquired at once.
//
// Liveness is a heartbeat TTL plus an owner PID probe (`holderIsAlive`). The
// holder refreshes a wall-clock heartbeat on each drain pass; a would-be drainer
// stands down while the lease is fresh and its owner process exists, and takes
// it over when the lease goes stale, its owner has exited, or it is absent.
// Worst-case takeover latency for a holder that is alive but no longer
// heartbeating is one TTL (15 seconds).
//
// The lease is a file in the directory the caller names (for a SQLite estate,
// the directory beside its queue database). QueueKit has no database-backed
// lease (row lock or advisory lock) for a Postgres estate.
//
// Wall-clock here is INFRASTRUCTURE (lease liveness), not the deterministic
// drain engine. Same exception that QueueKit's drain telemetry clock takes.

import Foundation
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif

/// A stream-keyed heartbeat-TTL drain lease.
///
/// One instance per (estate directory, stream) pair. Two different streams
/// produce independent lease files and can both be held simultaneously.
///
/// Owner identity is PID plus a per-process instance token (a nonce passed at
/// construction), so a reused PID after a crash cannot impersonate the prior
/// holder.
///
/// Shared by every drainer that keys its lease by stream name (the CorpusKit
/// encode and ingest queues, the GeniusLocusKit signal and dreaming drainers).
/// `Sendable`: a pure value type over Sendable stored properties (`URL`,
/// `String`, `TimeInterval`). The conformance lets `Corpus`'s non-isolated
/// `deinit` read a stored `DrainLease?` and call `release()` directly. `Corpus`
/// does not use an `isolated deinit`, because that triggers a cross-module
/// SIL-optimizer cycle under release whole-module optimization.
public struct DrainLease: Sendable {
    /// Path to the lease file: `<directory>/<stream>.drain.lease`.
    /// Each stream gets its own file, so leases are fully independent.
    public let leaseURL: URL

    /// Per-writer temp sibling for the atomic replace (write temp, then
    /// rename): `.<stream>.drain.lease.tmp.<owner>`. Unique by owner token so
    /// two concurrent writers never share a temp, and named by owner so a
    /// temp left by a killed writer can be told from a live one.
    let tmpURL: URL

    /// The lease directory, walked by `sweepStaleTemps`.
    private let directory: URL
    /// `.<stream>.drain.lease.tmp.`: the rest of a matching name is its
    /// writer's owner token.
    private let tmpPrefix: String
    /// `<stream>.drain.lease.sb-`: the temp-name prefix Foundation's atomic
    /// file write uses. Neither port's DrainLease writes one; `sweepStaleTemps`
    /// removes any it finds.
    private let legacyTmpPrefix: String

    /// Owner token: PID plus the caller-supplied instance nonce.
    /// Example: `"pid-1234-0x00007f..."`.
    public let owner: String

    /// A lease heartbeat older than this is reclaimable (the holder is
    /// presumed gone).
    public let ttl: TimeInterval

    /// The heartbeat refresh interval the drain loop should use. Callers
    /// heartbeat at this cadence to stay well inside the TTL. 5 s < 15 s TTL.
    public static let heartbeatInterval: TimeInterval = 5

    /// The default TTL (15 s). A lease whose holder is alive but not
    /// heartbeating blocks other drainers for this long.
    public static let defaultTTL: TimeInterval = 15

    /// - Parameters:
    ///   - directory: The durable queue directory for this estate.
    ///   - stream: The stream key (e.g. `"encode"`, `"dreaming"`). Used as the
    ///     lease filename prefix so different streams have independent leases.
    ///     This initializer does not check it against
    ///     `QueueIdentifier.maxStreamIDUTF8Bytes`. The temp name fails only once the
    ///     sanitised stream plus the owner token passes NAME_MAX; the write
    ///     then fails and `tryAcquire` returns false.
    ///     `QueueCheckpointStore.acquireDrainLease` refuses such a stream with
    ///     `invalidIdentifier` before it builds a lease.
    ///   - instanceToken: A per-process nonce that, combined with the PID,
    ///     uniquely identifies this drainer (prevents PID reuse impersonation).
    ///   - ttl: Time-to-live for a heartbeat before the lease is reclaimable.
    ///     Defaults to 15 seconds.
    public init(directory: URL, stream: String, instanceToken: String, ttl: TimeInterval = DrainLease.defaultTTL) {
        // Sanitise the stream key so the filename is safe on all platforms.
        let safe = stream.unicodeScalars.map {
            $0.isASCII && (CharacterSet.alphanumerics.contains($0) || $0 == "_" || $0 == "-")
                ? Character($0)
                : Character("_")
        }
        let safeStream = String(safe)
        self.leaseURL = directory.appendingPathComponent("\(safeStream).drain.lease", isDirectory: false)
        let owner = "pid-\(ProcessInfo.processInfo.processIdentifier)-\(instanceToken)"
        self.owner = owner
        // Sanitise the owner token for use in the temp filename (no slashes, spaces).
        let safeOwner = String(owner.unicodeScalars.map {
            $0.isASCII && (CharacterSet.alphanumerics.contains($0) || $0 == "_" || $0 == "-")
                ? Character($0)
                : Character("_")
        })
        self.directory = directory
        let tmpPrefix = ".\(safeStream).drain.lease.tmp."
        self.tmpPrefix = tmpPrefix
        self.tmpURL = directory.appendingPathComponent(tmpPrefix + safeOwner, isDirectory: false)
        self.legacyTmpPrefix = "\(safeStream).drain.lease.sb-"
        self.ttl = ttl
    }

    // MARK: - Public API

    /// Acquire the lease unless another live drainer holds a fresh one. Returns
    /// `true` iff this drainer holds the lease after the call.
    ///
    /// A lease whose owner process has exited is taken over at once. Returns
    /// `false` when the caller should stand down. `now` is the wall-clock
    /// instant (infrastructure — not the deterministic engine).
    public func tryAcquire(now: Date) -> Bool {
        sweepStaleTemps()
        if let held = read(), held.owner != owner, now.timeIntervalSince(held.at) <= ttl,
           Self.holderIsAlive(held.owner) {
            return false  // fresh and held by another live drainer — stand down
        }
        // Absent, ours, or stale → (re)claim, then re-read to resolve a write
        // race: atomic replace is last-writer-win; the losing writer sees the
        // winner's token on re-read and defers.
        write(now: now)
        return read()?.owner == owner
    }

    /// Refresh the heartbeat while this drainer actively holds the lease.
    ///
    /// Call at `DrainLease.heartbeatInterval` cadence (every ~5 s) while
    /// draining to prevent the lease expiring during a slow drain pass. Does
    /// not check ownership — the caller is responsible for only heartbeating
    /// when it successfully acquired.
    public func heartbeat(now: Date) {
        write(now: now)
    }

    /// Whether another drainer currently holds a fresh (non-expired) lease.
    ///
    /// Returns `true` iff the lease file exists, its heartbeat is within the
    /// TTL, its owner is not this drainer, and its owner process is alive.
    /// Use this to check if standing down is warranted without attempting an
    /// acquire.
    public func isHeldByOther(now: Date) -> Bool {
        guard let held = read() else { return false }
        return held.owner != owner && now.timeIntervalSince(held.at) <= ttl && Self.holderIsAlive(held.owner)
    }

    /// Whether the process that wrote `owner` (`pid-<pid>-<token>`) still
    /// exists. A lease whose owner has exited is stale at once, not after one
    /// TTL. Signal 0 probes existence without delivering anything; EPERM means
    /// the process exists but is not ours, so it counts as alive. An owner that
    /// does not carry a pid is treated as alive, so an unknown writer is never
    /// stepped on.
    static func holderIsAlive(_ owner: String) -> Bool {
        let parts = owner.split(separator: "-", maxSplits: 2)
        guard parts.count >= 2, parts[0] == "pid", let pid = pid_t(parts[1]) else { return true }
        if kill(pid, 0) == 0 { return true }
        return errno == EPERM
    }

    /// Release the lease on clean teardown. Removes the lease file so another
    /// drainer can take over immediately rather than waiting out the TTL.
    /// Only removes the file if this drainer still holds it.
    public func release() {
        if read()?.owner == owner {
            try? FileManager.default.removeItem(at: leaseURL)
        }
        try? FileManager.default.removeItem(at: tmpURL)
    }

    /// Remove the temp files that writers which no longer exist left beside
    /// the lease. A writer killed between writing its temp and renaming it
    /// leaves `.<stream>.drain.lease.tmp.<owner>` behind; a temp whose owner is
    /// dead is garbage, since a completed write renames its temp away. The
    /// `<stream>.drain.lease.sb-*` names (Foundation's atomic-write temps) are
    /// always garbage: no DrainLease writes them. Runs on every acquire, so an
    /// estate heals the first time it is opened again. Temps of live owners
    /// (another drainer mid-write) are left alone.
    private func sweepStaleTemps() {
        guard let names = try? FileManager.default.contentsOfDirectory(atPath: directory.path) else { return }
        for name in names {
            let deadOwnerTemp = name.hasPrefix(tmpPrefix)
                && String(name.dropFirst(tmpPrefix.count)) != owner
                && !Self.holderIsAlive(String(name.dropFirst(tmpPrefix.count)))
            if deadOwnerTemp || name.hasPrefix(legacyTmpPrefix) {
                try? FileManager.default.removeItem(at: directory.appendingPathComponent(name, isDirectory: false))
            }
        }
    }

    // MARK: - File I/O — format: `<owner>\n<epochSeconds>`

    private func read() -> (owner: String, at: Date)? {
        guard let text = try? String(contentsOf: leaseURL, encoding: .utf8) else { return nil }
        let parts = text.split(separator: "\n", maxSplits: 1)
        guard parts.count == 2,
              let secs = Double(parts[1].trimmingCharacters(in: .whitespacesAndNewlines))
        else { return nil }
        return (String(parts[0]), Date(timeIntervalSince1970: secs))
    }

    private func write(now: Date) {
        let body = "\(owner)\n\(now.timeIntervalSince1970)"
        // Atomic replace: write a per-writer temp, then rename(2) over the
        // lease, so a concurrent reader never sees a torn file and concurrent
        // claimers resolve to one last-writer winner. The temp is written
        // plainly, not with Foundation's atomic option, which adds a second,
        // anonymously named temp that a killed writer would leave behind. A
        // temp that could not become the lease is removed.
        guard (try? body.write(to: tmpURL, atomically: false, encoding: .utf8)) != nil else { return }
        if rename(tmpURL.path, leaseURL.path) != 0 {
            try? FileManager.default.removeItem(at: tmpURL)
        }
    }
}
