// FilesystemBackend.swift
// Kept whole past 150 lines: its members use the private hlc property (an HLCBox), the maildir directory properties and renameNoReplace.
//
// POSIX maildir-style queue backend per QUEUEKIT_SPEC I-2, I-3, B-1 to B-7 and C-7.
// Semantics derived from Postfix deliver_maildir() (Wietse Venema,
// IBM T.J. Watson Research). No C code: the equivalent POSIX calls
// are invoked through Foundation and Darwin/Glibc.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC, and the rest) live in
// SubstrateTypes, SubstrateKernel, and SubstrateML. The inventory is in
// docs/engineering/HARNESS_REFERENCE.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc

// Resolve dynamically for a C-convention call without a link-time dependency on
// glibc 2.28. A missing symbol must fail closed, never use a replacing rename.
private func queuekitRenameAt2(
    _ oldDirectory: Int32, _ oldPath: UnsafePointer<CChar>,
    _ newDirectory: Int32, _ newPath: UnsafePointer<CChar>, _ flags: UInt32
) -> Int32 {
    // Glibc's RTLD_DEFAULT is a null handle.
    guard let symbol = dlsym(UnsafeMutableRawPointer(bitPattern: 0), "renameat2") else {
        errno = ENOTSUP
        return -1
    }
    typealias RenameAt2 = @convention(c) (
        Int32, UnsafePointer<CChar>, Int32, UnsafePointer<CChar>, UInt32
    ) -> Int32
    let renameAt2 = unsafeBitCast(symbol, to: RenameAt2.self)
    return renameAt2(oldDirectory, oldPath, newDirectory, newPath, flags)
}
#endif

public final class FilesystemBackend: QueueBackend, @unchecked Sendable {
    public let root: URL
    public let claimGate: (any QueueClaimGate)?
    private let hlc: HLCBox

    public init(root: URL, hlcGenerator: HLCGenerator, claimGate: (any QueueClaimGate)? = nil) throws {
        self.root = root
        self.claimGate = claimGate
        self.hlc = HLCBox(hlcGenerator)
        try QueueKit.ensureMaildir(root: root)
    }

    private var tmpDir: URL { root.appendingPathComponent("tmp") }
    var newDir: URL { root.appendingPathComponent("new") }
    var curDir: URL { root.appendingPathComponent("cur") }
    var claimDir: URL { root.appendingPathComponent("claim") }
    private var doneDir: URL { root.appendingPathComponent("done") }

    /// Length of the claim-name prefix: 32 lowercase hex chars (a hyphenless
    /// UUIDv4) plus one `-` separator. A claim-in-progress file is named
    /// `claim/<32hex>-<original filename>`; stripping exactly this many
    /// characters recovers the original name. The length is a protocol constant:
    /// producers and drainers in any language strip the same prefix from a
    /// shared maildir. See QUEUEKIT_SPEC I-3.
    static let claimPrefixLength = 33

    /// Publish without replacing a destination; return zero or the captured errno.
    ///
    /// Both Swift and Rust use native no-replace rename: Darwin's renamex_np
    /// with RENAME_EXCL, or Linux's renameat2 with RENAME_NOREPLACE. Do not use
    /// link + unlink: two drainers could each link new/X into a distinct
    /// claim/<token>-X and both win, violating I-3's exclusive claim.
    /// EINVAL/ENOTSUP on filesystems without no-replace support fail closed as
    /// renameFailed; there is no fallback to a replacing rename.
    static func renameNoReplace(_ src: String, _ dst: String) -> Int32 {
        src.withCString { source in
            dst.withCString { destination in
                #if canImport(Darwin)
                let rc = renamex_np(source, destination, UInt32(RENAME_EXCL))
                #else
                // RENAME_NOREPLACE is bit 0 in the Linux renameat2 ABI.
                let rc = queuekitRenameAt2(
                    AT_FDCWD, source, AT_FDCWD, destination, UInt32(1))
                #endif
                return rc == 0 ? 0 : errno
            }
        }
    }

    /// Atomically claim `new/<entry>`, returning true if THIS caller won.
    ///
    /// A replacing `rename(new/X → cur/X)` is NOT a safe claim: POSIX mandates
    /// that when `old` and `new` resolve to the same existing file, rename
    /// returns success and performs no action. In the concurrent-drain race a
    /// losing drainer can resolve `src` before the winner's rename commits and
    /// `dst` after it — both then reference the same inode and the loser gets
    /// a success no-op, i.e. a duplicate claim.
    ///
    /// So the claim is two native no-replace renames:
    ///   1. `new/<entry>` → `claim/<32hex>-<entry>` — the destination is
    ///      unique to this claim attempt and does not pre-exist, so the
    ///      same-file rule can never manufacture a second success; exactly one
    ///      caller wins, every concurrent loser gets ENOENT.
    ///   2. `claim/<32hex>-<entry>` → `cur/<entry>` — the winner exclusively
    ///      owns the source. A destination collision throws renameFailed(EEXIST),
    ///      leaves the occupant intact and keeps the claimed job in claim/ for
    ///      reclaim. Successful publication keeps `cur/` names unchanged for
    ///      `complete`/`inFlight`/`reclaimInFlight`.
    ///
    /// A crash between the two renames strands the file in `claim/`; the
    /// mount-time `reclaimInFlight` sweeps it back to `new/`.
    private func claimEntry(_ entry: String) throws -> Bool {
        let src = newDir.appendingPathComponent(entry).path
        let token = UUID().uuidString
            .replacingOccurrences(of: "-", with: "").lowercased()
        let claimPath = claimDir.appendingPathComponent("\(token)-\(entry)").path
        var err = Self.renameNoReplace(src, claimPath)
        if err != 0 {
            // A concurrent drainer moved it out of new/ first — it won.
            if err == ENOENT { return false }
            throw QueueError.renameFailed(
                from: src, to: claimPath,
                underlying: NSError(
                    domain: NSPOSIXErrorDomain, code: Int(err), userInfo: nil))
        }
        let dst = curDir.appendingPathComponent(entry).path
        // Fail-closed (SPEC §5 B-3): if the publish rename fails, the job is
        // safe in claim/ and the next mount's reclaim recovers it.
        err = Self.renameNoReplace(claimPath, dst)
        if err != 0 {
            throw QueueError.renameFailed(
                from: claimPath, to: dst,
                underlying: NSError(
                    domain: NSPOSIXErrorDomain, code: Int(err), userInfo: nil))
        }
        return true
    }

    // MARK: - write (SPEC B-1)

    public func write(_ job: Job) async throws {
        // Validate before any filesystem path construction (SPEC § 6).
        try QueueIdentifier.validateIdentifiers(of: job)
        let filename = WireFormat.filename(for: job)
        let tmpPath = tmpDir.appendingPathComponent(filename).path
        let newPath = newDir.appendingPathComponent(filename).path

        let encoded: Data
        do {
            encoded = try WireFormat.encoder.encode(job)
        } catch {
            throw QueueError.writeFailed(underlying: error)
        }

        try Self.atomicWriteAndRename(
            data: encoded,
            tmpPath: tmpPath,
            newPath: newPath,
            newDir: newDir.path)
    }

    // Batch enqueue: write all job files, then fsync new/ ONCE. The per-job
    // `write` fsyncs each file and the new/ directory; a bulk reindex enqueuing
    // tens of thousands of jobs serial-fsyncs a full core. Each file is still
    // written O_EXCL + renamed into new/, but the durability barrier is a single
    // new/ fsync for the whole batch.
    //
    // Safe durability: a crash before the final fsync may lose some just-enqueued
    // jobs, but the bulk producer (reindex) derives its jobs from the durable
    // estate, so the next resume's reindex re-enqueues any drawer still missing
    // its index (AT-LEAST-ONCE via the estate as source of truth). Streaming
    // capture keeps per-job durability via `write`.
    public func writeBatch(_ jobs: [Job]) async throws -> Int {
        guard !jobs.isEmpty else { return 0 }
        // Validate every job before the first file is created, so a refused
        // batch leaves nothing in the queue (SPEC § 6).
        for job in jobs {
            try QueueIdentifier.validateIdentifiers(of: job)
        }
        var written = 0
        for job in jobs {
            let filename = WireFormat.filename(for: job)
            let encoded: Data
            do {
                encoded = try WireFormat.encoder.encode(job)
            } catch {
                throw QueueError.writeFailed(underlying: error)
            }
            try Self.writeAndRenameNoFsync(
                data: encoded,
                tmpPath: tmpDir.appendingPathComponent(filename).path,
                newPath: newDir.appendingPathComponent(filename).path)
            written += 1
        }
        // Single durability barrier for the whole batch.
        let dfd = newDir.path.withCString { open($0, O_RDONLY) }
        if dfd >= 0 {
            _ = fsync(dfd)
            close(dfd)
        }
        return written
    }

    /// The SPEC B-1 durable write, as steps 3–8 below (steps 1–2, validating
    /// the identifiers and encoding the job, are the caller's). Open
    /// O_CREAT|O_EXCL, write, fsync, close, rename, then fsync the destination
    /// directory.
    static func atomicWriteAndRename(
        data: Data,
        tmpPath: String,
        newPath: String,
        newDir: String
    ) throws {
        // Step 3: O_CREAT | O_EXCL. Mode 0600 (owner r/w only) — queue files
        // carry encoded job payloads that may include sensitive content from
        // the estate. Restrict access to the owning process (defense in depth).
        let fd = tmpPath.withCString { open($0, O_CREAT | O_EXCL | O_WRONLY, 0o600) }
        guard fd >= 0 else {
            throw QueueError.writeFailed(
                underlying: NSError(
                    domain: NSPOSIXErrorDomain, code: Int(errno),
                    userInfo: [NSLocalizedDescriptionKey:
                        "open O_CREAT|O_EXCL failed for \(tmpPath)"]))
        }
        // Step 4 + 5: write + fsync (do not close before fsync)
        var written = 0
        let total = data.count
        let writeOK: Bool = data.withUnsafeBytes { buf in
            guard let base = buf.baseAddress else { return false }
            while written < total {
                let w = Darwin.write(fd, base.advanced(by: written),
                                     total - written)
                if w < 0 {
                    if errno == EINTR { continue }
                    return false
                }
                written += w
            }
            return true
        }
        if !writeOK {
            close(fd)
            unlink(tmpPath)
            throw QueueError.writeFailed(
                underlying: NSError(
                    domain: NSPOSIXErrorDomain, code: Int(errno),
                    userInfo: nil))
        }
        if fsync(fd) != 0 {
            close(fd)
            unlink(tmpPath)
            throw QueueError.writeFailed(
                underlying: NSError(
                    domain: NSPOSIXErrorDomain, code: Int(errno),
                    userInfo: nil))
        }
        // Step 6: close
        close(fd)

        // Step 7: no-replace rename tmp -> new
        var renameErr = Self.renameNoReplace(tmpPath, newPath)
        if renameErr != 0 {
            if renameErr == ENOENT {
                // new/ removed mid-flight. Recreate and retry once.
                let parent = URL(fileURLWithPath: newPath)
                    .deletingLastPathComponent()
                try? FileManager.default.createDirectory(
                    at: parent, withIntermediateDirectories: true)
                renameErr = Self.renameNoReplace(tmpPath, newPath)
                if renameErr != 0 {
                    unlink(tmpPath)
                    // A retry can collide or find no native no-replace support
                    // too; preserve the rename failure category for those cases.
                    if renameErr == EEXIST || renameErr == EINVAL || renameErr == ENOTSUP {
                        throw QueueError.renameFailed(
                            from: tmpPath, to: newPath,
                            underlying: NSError(
                                domain: NSPOSIXErrorDomain,
                                code: Int(renameErr), userInfo: nil))
                    }
                    throw QueueError.writeFailed(
                        underlying: NSError(
                            domain: NSPOSIXErrorDomain,
                            code: Int(renameErr), userInfo: nil))
                }
            } else if renameErr == EXDEV {
                unlink(tmpPath)
                throw QueueError.writeFailed(
                    underlying: NSError(
                        domain: NSPOSIXErrorDomain,
                        code: Int(EXDEV),
                        userInfo: [NSLocalizedDescriptionKey:
                            "tmp/ and new/ on different filesystems"]))
            } else {
                unlink(tmpPath)
                throw QueueError.renameFailed(
                    from: tmpPath, to: newPath,
                    underlying: NSError(
                        domain: NSPOSIXErrorDomain,
                        code: Int(renameErr), userInfo: nil))
            }
        }

        // Step 8: fsync the destination directory.
        let dfd = newDir.withCString { open($0, O_RDONLY) }
        if dfd >= 0 {
            _ = fsync(dfd)
            close(dfd)
        }
    }

    /// Write `data` to `tmpPath` (O_CREAT|O_EXCL) and rename to `newPath`, WITHOUT
    /// any fsync. Used by `writeBatch` and `completeBatch`, each of which fsyncs
    /// its destination directory (`new/`, `done/`) ONCE for the whole batch
    /// instead of per file. A crash before that single barrier can lose a
    /// just-enqueued job (the bulk producer re-enqueues it from the estate) or
    /// leave a job in cur/ with its signal in done/. Reclaim redelivers that job,
    /// but completion fails with renameFailed(EEXIST) until the stale signal is
    /// removed. The rename retry-on-ENOENT mirrors atomicWriteAndRename.
    static func writeAndRenameNoFsync(
        data: Data,
        tmpPath: String,
        newPath: String
    ) throws {
        // Mode 0600 (owner r/w only) — queue files carry job payloads that may
        // include sensitive estate content. Mirrors atomicWriteAndRename.
        let fd = tmpPath.withCString { open($0, O_CREAT | O_EXCL | O_WRONLY, 0o600) }
        guard fd >= 0 else {
            throw QueueError.writeFailed(
                underlying: NSError(
                    domain: NSPOSIXErrorDomain, code: Int(errno),
                    userInfo: [NSLocalizedDescriptionKey:
                        "open O_CREAT|O_EXCL failed for \(tmpPath)"]))
        }
        var written = 0
        let total = data.count
        let writeOK: Bool = data.withUnsafeBytes { buf in
            guard let base = buf.baseAddress else { return false }
            while written < total {
                let w = Darwin.write(fd, base.advanced(by: written), total - written)
                if w < 0 {
                    if errno == EINTR { continue }
                    return false
                }
                written += w
            }
            return true
        }
        close(fd)
        if !writeOK {
            unlink(tmpPath)
            throw QueueError.writeFailed(
                underlying: NSError(
                    domain: NSPOSIXErrorDomain, code: Int(errno), userInfo: nil))
        }
        var renameErr = Self.renameNoReplace(tmpPath, newPath)
        if renameErr == ENOENT {
            let parent = URL(fileURLWithPath: newPath).deletingLastPathComponent()
            try? FileManager.default.createDirectory(
                at: parent, withIntermediateDirectories: true)
            renameErr = Self.renameNoReplace(tmpPath, newPath)
        }
        if renameErr != 0 {
            unlink(tmpPath)
            throw QueueError.renameFailed(
                from: tmpPath, to: newPath,
                underlying: NSError(
                    domain: NSPOSIXErrorDomain, code: Int(renameErr), userInfo: nil))
        }
    }

    // MARK: - pendingCount (telemetry depth probe)

    public func pendingCount() async throws -> Int {
        // Count files in `new/` and in `claim/`. A file in `new/` is a pending
        // job not yet claimed; a file in `claim/` is a job between the two
        // renames of `claimEntry` (SPEC I-3), whose claim is not yet published
        // and which a failed publish leaves for reclaim, so it is still
        // pending. Counting it keeps the transit visible: without it a job in
        // `claim/` is in neither frontier, and `awaitDrain` reads that
        // momentary drop as progress. `new/` is read before `claim/`, the
        // order a job moves in, so a moving job is counted once or twice,
        // never missed. A non-existent directory counts zero; any other
        // listing error throws `backendUnavailable`, so a failed
        // read is never reported as an empty frontier.
        try [newDir, claimDir].reduce(0) { count, dir in
            count + (try Self.frontierEntries(dir, probe: "pendingCount")).count
        }
    }

    /// The entries of one queue directory: `[]` when it does not
    /// exist, `backendUnavailable` on any other listing error.
    static func frontierEntries(_ dir: URL, probe: String) throws -> [String] {
        do {
            return try FileManager.default.contentsOfDirectory(atPath: dir.path)
        } catch CocoaError.fileReadNoSuchFile {
            return []
        } catch {
            throw QueueError.backendUnavailable(
                detail: "\(probe) list \(dir.lastPathComponent)/: \(error)")
        }
    }

    /// Receives the refused source path immediately before its B-6 move to
    /// done/. Nil in the product; tests bind it to model a competing drainer
    /// taking the source before the move.
    @TaskLocal static var beforeRefusedFileMove: (@Sendable (String) -> Void)? = nil

    /// Retire a refused file without throwing, logging its retirement or move
    /// failure. ENOENT is silent only when the source is gone.
    private static func retireRefusedFile(_ entry: String, from sourcePath: String, to donePath: String) {
        beforeRefusedFileMove?(sourcePath)
        let moved = renameNoReplace(sourcePath, donePath)
        if moved == 0 {
            RefusedJobLog.write(file: entry)
        } else {
            if moved == ENOENT {
                // A missing done/ also yields ENOENT. lstat distinguishes a
                // source taken by another drainer from a still-present entry,
                // including a dangling symlink. Other probe errors do not
                // establish absence, so they must not silence the move failure.
                var info = stat()
                if lstat(sourcePath, &info) != 0 && errno == ENOENT { return }
            }
            RefusedJobLog.write(notRetired: entry, errno: moved)
        }
    }

    // MARK: - Stream-scoped drain

    func claimFromNew(stream: StreamID, limit: Int) throws -> [(job: Job, sessionID: SessionID)] {
        let fm = FileManager.default
        let entries: [String]
        do {
            entries = try fm.contentsOfDirectory(atPath: newDir.path).sorted()
        } catch {
            throw QueueError.backendUnavailable(
                detail: "cannot list new/ for stream drain: \(error)")
        }

        // Decode each file WHILE it is still in new/ — a read does not claim it —
        // and claim ONLY matching-stream files (two-step, via claimEntry).
        // Non-matching files are never touched, so concurrent drainers of
        // different streams (encode + dreaming) cannot steal or race on each
        // other's jobs. Recall-driven dreaming requires that one stream's drain
        // never disturbs another's.
        var results: [(Job, SessionID)] = []
        for entry in entries {
            if results.count >= limit { break }
            let newPath = newDir.appendingPathComponent(entry).path
            let data: Data
            do {
                data = try Data(contentsOf: URL(fileURLWithPath: newPath))
            } catch {
                continue  // gone (claimed by another drainer) or unreadable — skip
            }
            do {
                let job = try WireFormat.decoder.decode(Job.self, from: data)
                guard job.streamID == stream else {
                    continue  // belongs to another stream — leave it in new/
                }
                // Two-step exclusive claim (see claimEntry): a same-stream
                // drainer that won the race moved it out of new/ first →
                // claimEntry returns false → skip.
                if try claimEntry(entry) {
                    results.append((job, SessionID.mint()))
                }
            } catch let e as QueueError {
                throw e
            } catch {
                // Undecodable poison (B-6): attempt retirement to done/ and
                // log one line naming the file on success or any failure.
                // ENOENT is silent only when another drainer took the source.
                // A failed move leaves a present file in new/ without throwing;
                // the drain continues.
                let donePath = doneDir.appendingPathComponent(entry).path
                Self.retireRefusedFile(entry, from: newPath, to: donePath)
            }
        }
        results.sort { $0.0.submittedAt < $1.0.submittedAt }
        return results.map { ($0.0, $0.1) }
    }

    /// Count pending jobs in `new/` and `claim/` that belong to `stream`.
    ///
    /// Scans `new/` then `claim/` (a job between the two claim renames is
    /// still pending; see `pendingCount()`), decodes each file, and counts
    /// those whose `job.streamID == stream`. Non-claiming: no file moves.
    public func pendingCount(stream: StreamID) async throws -> Int {
        var count = 0
        for dir in [newDir, claimDir] {
            for entry in try Self.frontierEntries(dir, probe: "pendingCount(stream:)") {
                let path = dir.appendingPathComponent(entry).path
                guard let data = try? Data(contentsOf: URL(fileURLWithPath: path)),
                      let job = try? WireFormat.decoder.decode(Job.self, from: data)
                else { continue }
                if job.streamID == stream { count += 1 }
            }
        }
        return count
    }

    func claimFromNew(limit: Int) throws -> [(job: Job, sessionID: SessionID)] {
        let fm = FileManager.default
        let entries: [String]
        do {
            entries = try fm.contentsOfDirectory(atPath: newDir.path).sorted()
        } catch {
            throw QueueError.backendUnavailable(
                detail: "cannot list new/: \(error)")
        }

        var results: [(Job, SessionID)] = []
        for entry in entries {
            if results.count >= limit { break }
            // Two-step exclusive claim per file (see claimEntry): a losing
            // concurrent drainer gets false, never a duplicate success.
            guard try claimEntry(entry) else { continue }
            let path = curDir.appendingPathComponent(entry).path
            let data: Data
            do {
                data = try Data(contentsOf: URL(fileURLWithPath: path))
            } catch {
                // Read failure: leave in cur/ for inspection
                continue
            }
            do {
                let job = try WireFormat.decoder.decode(Job.self, from: data)
                results.append((job, SessionID.mint()))
            } catch {
                // Decode failure (QUEUEKIT_SPEC B-6): attempt retirement to
                // done/ and never hand the file out. No signal file or status
                // is written; completed() skips it because listJobs drops
                // entries that do not decode. A failed move leaves a present
                // file in cur/ without throwing. Success or any failure logs
                // one line naming the file, never its content; ENOENT is silent
                // only when another drainer took the source. The drain continues.
                let donePath = doneDir.appendingPathComponent(entry).path
                Self.retireRefusedFile(entry, from: path, to: donePath)
            }
        }
        results.sort { $0.0.submittedAt < $1.0.submittedAt }
        return results.map { ($0.0, $0.1) }
    }

    // MARK: - reclaim (crash recovery)

    @discardableResult
    public func reclaimInFlight() async throws -> Int {
        var reclaimed = 0
        let claimEntries = try Self.frontierEntries(claimDir, probe: "reclaimInFlight").sorted()
        for entry in claimEntries {
            guard entry.count > Self.claimPrefixLength,
                  Array(entry)[Self.claimPrefixLength - 1] == "-"
            else { continue }
            let original = String(entry.dropFirst(Self.claimPrefixLength))
            try renameForReclaim(
                from: claimDir.appendingPathComponent(entry).path,
                to: newDir.appendingPathComponent(original).path,
                reclaimed: &reclaimed)
        }

        let entries = try Self.frontierEntries(curDir, probe: "reclaimInFlight").sorted()
        for entry in entries {
            try renameForReclaim(
                from: curDir.appendingPathComponent(entry).path,
                to: newDir.appendingPathComponent(entry).path,
                reclaimed: &reclaimed)
        }
        return reclaimed
    }

    /// One reclaim rename: success counts, ENOENT (already moved by a
    /// concurrent caller — not expected at mount) is skipped, anything else
    /// propagates fail-closed.
    private func renameForReclaim(
        from src: String, to dst: String, reclaimed: inout Int
    ) throws {
        let err = Self.renameNoReplace(src, dst)
        if err == 0 {
            reclaimed += 1
        } else if err == ENOENT {
            return
        } else {
            throw QueueError.renameFailed(
                from: src, to: dst,
                underlying: NSError(
                    domain: NSPOSIXErrorDomain, code: Int(err), userInfo: nil))
        }
    }

    // MARK: - watch (SPEC B-3)

    public func watch(
        handler: @escaping @Sendable (Job, SessionID) async throws -> Void
    ) async throws {
        // Cancellation (SPEC B-3): a CancellationError that reaches here while
        // this Task is cancelled is the normal end of the watch, so `watch`
        // returns. It typically comes from the handler awaiting a cancellable
        // call such as `Task.sleep`. Every other error propagates, including a
        // CancellationError raised while the Task is NOT cancelled: that one is
        // the handler's own error, not a stop request.
        do {
            try await watchUntilCancelledOrFailed(handler: handler)
        } catch is CancellationError where Task.isCancelled {
            return
        }
    }

    /// The watch loop behind `watch`: rethrows every error, cancellation included.
    private func watchUntilCancelledOrFailed(
        handler: @escaping @Sendable (Job, SessionID) async throws -> Void
    ) async throws {
        try await Watcher.watchNewDirectory(at: newDir) { [weak self] in
            guard let self else { return }
            while true {
                guard let batch = try await self.claimIfOpen(
                    stream: nil, limit: QueueClaim.defaultBatchLimit)
                else {
                    try await Task.sleep(for: QueueClaim.gateRetryInterval)
                    continue
                }
                if batch.isEmpty { break }
                for pair in batch {
                    try await handler(pair.0, pair.1)
                }
            }
        }
    }

    // MARK: - complete (SPEC B-4)

    public func complete(
        _ jobID: JobID,
        status: ObservationStatus,
        artifacts: [ArtifactRef]
    ) async throws {
        // Validate before signal file path construction.
        try QueueIdentifier.validate(jobID.rawValue)
        guard status.isTerminal else {
            throw QueueError.invalidTerminalStatus(status)
        }
        guard let match = try claimedFileName(for: jobID) else {
            throw QueueError.jobNotFound(jobID)
        }

        // Build the signal and write it BEFORE renaming the job
        // file (SPEC B-4). The signal file format is QUEUEKIT_INTERFACE § 2
        // `SignalFile`.
        // SPEC I-8: sanctioned infrastructure clock read (HLC physical time at completion).
        // Stamped before any write, so a counterExhausted refusal leaves
        // no signal and the job in cur/.
        let completedHLC = try hlc.next(
            now: EpochMillis.from(Date()))
        let signal = SignalFile(
            jobID: jobID, status: status,
            artifacts: artifacts, completedAt: completedHLC)
        let signalData = try WireFormat.encoder.encode(signal)
        let signalPath = doneDir.appendingPathComponent(
            "\(jobID.rawValue).signal").path
        try Self.atomicWriteAndRename(
            data: signalData,
            tmpPath: tmpDir.appendingPathComponent(
                "\(jobID.rawValue).signal").path,
            newPath: signalPath,
            newDir: doneDir.path)

        let src = curDir.appendingPathComponent(match).path
        let dst = doneDir.appendingPathComponent(match).path
        let err = Self.renameNoReplace(src, dst)
        if err != 0 {
            // This call published the signal, but the job stayed in cur/.
            // Withdraw only our signal so a refused completion can be retried.
            unlink(signalPath)
            throw QueueError.renameFailed(
                from: src, to: dst,
                underlying: NSError(
                    domain: NSPOSIXErrorDomain,
                    code: Int(err), userInfo: nil))
        }
    }

    // Batch completion: ONE cur/ scan builds a suffix→filenames index, with
    // candidates in ascending byte-wise name order. cur/ is shared across
    // streams, which may contain '-': stream x/job a-b and stream x-a/job b
    // share the "-x-a-b" ending. A suffix is only a candidate; decode the job
    // and confirm its stored id BEFORE writing a signal. The first confirmed
    // match in name order wins, as in `complete`.
    //
    // Index every suffix after a '-' in one pass over the sorted names, rather
    // than rescanning cur/ for each completion; skip files already retired in
    // this batch. Each signal is written and renamed before its job file,
    // without per-job fsync; done/ is fsynced ONCE at the end, and a throw
    // (renameFailed, counterExhausted) skips that fsync. counterExhausted is
    // thrown at the job whose stamp is refused, before anything is written for
    // it: that job stays in cur/ with no signal, and completions earlier in the
    // batch stand. Reclaim redelivers jobs left in cur/ after a crash. If their
    // signal survived in done/, completion fails with renameFailed(EEXIST)
    // until that signal is removed.
    public func completeBatch(
        _ completions: [(jobID: JobID, status: ObservationStatus)]
    ) async throws -> Int {
        guard !completions.isEmpty else { return 0 }
        // Validate all identifiers before touching the filesystem.
        for c in completions {
            try QueueIdentifier.validate(c.jobID.rawValue)
        }
        for c in completions where !c.status.isTerminal {
            throw QueueError.invalidTerminalStatus(c.status)
        }

        // One scan: every filename suffix → candidates in byte-wise name order.
        let entries = try Self.frontierEntries(curDir, probe: "completeBatch")
        var byID: [String: [String]] = [:]
        byID.reserveCapacity(entries.count)
        for name in entries.sorted(by: {
            $0.utf8.lexicographicallyPrecedes($1.utf8)
        }) {
            for dash in name.indices where name[dash] == "-" {
                byID[String(name[name.index(after: dash)...]), default: []].append(name)
            }
        }

        var completed = 0
        var retired: Set<String> = []
        for c in completions {
            // Unreadable, undecodable, mismatched, or already retired files
            // cannot authorize a signal or rename.
            guard let match = byID[c.jobID.rawValue]?.first(where: { name in
                guard !retired.contains(name),
                      let data = try? Data(contentsOf: curDir.appendingPathComponent(name)),
                      let job = try? WireFormat.decoder.decode(Job.self, from: data)
                else { return false }
                return job.id == c.jobID
            }) else { continue }
            // SPEC I-8: sanctioned infrastructure clock read (HLC physical time at completion).
            // Stamped before this job's writes: counterExhausted leaves it in cur/.
            let completedHLC = try hlc.next(
                now: EpochMillis.from(Date()))
            let signal = SignalFile(
                jobID: c.jobID, status: c.status,
                artifacts: [], completedAt: completedHLC)
            let signalData = try WireFormat.encoder.encode(signal)
            // Write + rename WITHOUT a per-file/dir fsync (batched below).
            let signalPath = doneDir.appendingPathComponent("\(c.jobID.rawValue).signal").path
            try Self.writeAndRenameNoFsync(
                data: signalData,
                tmpPath: tmpDir.appendingPathComponent("\(c.jobID.rawValue).signal").path,
                newPath: signalPath)
            let src = curDir.appendingPathComponent(match).path
            let dst = doneDir.appendingPathComponent(match).path
            let err = Self.renameNoReplace(src, dst)
            if err != 0 {
                // This iteration published the signal, but its job stayed in
                // cur/. Withdraw only that signal so completion can be retried.
                unlink(signalPath)
                throw QueueError.renameFailed(
                    from: src, to: dst,
                    underlying: NSError(
                        domain: NSPOSIXErrorDomain, code: Int(err), userInfo: nil))
            }
            retired.insert(match)
            completed += 1
        }

        // Single durability barrier for the whole batch.
        let dfd = doneDir.path.withCString { open($0, O_RDONLY) }
        if dfd >= 0 {
            _ = fsync(dfd)
            close(dfd)
        }
        return completed
    }

    // MARK: - inFlight / completed

    public func inFlight() async throws -> [Job] {
        try listJobs(in: curDir, filter: nil)
    }

    public func completed(streamID: StreamID?) async throws -> [Job] {
        try listJobs(in: doneDir, filter: streamID).filter { _ in true }
    }

    // MARK: - purgeCompleted (SPEC B-10)

    /// Receives each path immediately before the purge unlinks it: the job
    /// file, then, when the job file was unlinked, its signal. Nil in the
    /// product; tests bind it to model a concurrent purger removing a file, or
    /// a failing unlink.
    @TaskLocal static var beforePurgeUnlink: (@Sendable (String) -> Void)? = nil

    /// The purge's sync of done/: called with done/'s open descriptor, only
    /// when at least one job file was unlinked, also when a later unlink
    /// fails. Tests bind it to observe the real sync and must call fsync
    /// themselves.
    @TaskLocal static var purgeDoneSync: @Sendable (Int32) -> Int32 = { fsync($0) }

    /// Remove at most `limit` signalled done jobs of `stream` submitted before
    /// `cutoff`, oldest submit HLC first. Unreadable or unsignalled files stay:
    /// only a decodable job paired with its signal is safe to purge.
    public func purgeCompleted(stream: StreamID, submittedBefore cutoff: Date, limit: Int) async throws -> Int {
        guard limit > 0 else { return 0 }
        let cutoffMillis = EpochMillis.from(cutoff)
        var candidates: [(name: String, job: Job)] = []
        for name in try Self.frontierEntries(doneDir, probe: "purgeCompleted").sorted()
        where !name.hasSuffix(".signal") {
            guard let data = try? Data(contentsOf: doneDir.appendingPathComponent(name)),
                  let job = try? WireFormat.decoder.decode(Job.self, from: data),
                  job.streamID == stream,
                  job.submittedAt.physicalTime < cutoffMillis,
                  (try? QueueIdentifier.validate(job.id.rawValue)) != nil,
                  FileManager.default.fileExists(atPath: doneDir.appendingPathComponent("\(job.id.rawValue).signal").path)
            else { continue }
            candidates.append((name, job))
        }
        candidates.sort {
            if $0.job.submittedAt != $1.job.submittedAt {
                return $0.job.submittedAt < $1.job.submittedAt
            }
            return $0.name < $1.name
        }

        var removed = 0
        defer {
            // One best-effort durability barrier, including a partial purge
            // whose later unlink fails after an earlier job was removed.
            if removed > 0 {
                let dfd = doneDir.path.withCString { open($0, O_RDONLY) }
                if dfd >= 0 {
                    _ = Self.purgeDoneSync(dfd)
                    close(dfd)
                }
            }
        }
        for candidate in candidates.prefix(limit) {
            // Job first: a crash leaves only an inert signal. Signal first
            // would strand a job that no longer qualifies for a later purge.
            let jobFilePath = doneDir.appendingPathComponent(candidate.name).path
            Self.beforePurgeUnlink?(jobFilePath)
            guard try Self.unlinkForPurge(jobFilePath) else { continue }
            removed += 1
            let signalPath = doneDir.appendingPathComponent("\(candidate.job.id.rawValue).signal").path
            Self.beforePurgeUnlink?(signalPath)
            _ = try Self.unlinkForPurge(signalPath)
        }
        return removed
    }

    /// Unlink either half of a done pair; a concurrent purger's ENOENT is
    /// harmless, while every other errno must reach the caller as writeFailed.
    private static func unlinkForPurge(_ path: String) throws -> Bool {
        if unlink(path) == 0 { return true }
        let failure = errno
        if failure == ENOENT { return false }
        throw QueueError.writeFailed(
            underlying: NSError(domain: NSPOSIXErrorDomain, code: Int(failure)))
    }

    private func listJobs(in dir: URL, filter: StreamID?) throws -> [Job] {
        let entries = try Self.frontierEntries(dir, probe: "listJobs")
        var jobs: [Job] = []
        for e in entries.sorted() where !e.hasSuffix(".signal") {
            let p = dir.appendingPathComponent(e).path
            guard let data = try? Data(contentsOf: URL(fileURLWithPath: p))
            else { continue }
            guard let job = try? WireFormat.decoder.decode(
                Job.self, from: data) else { continue }
            if let f = filter, job.streamID != f { continue }
            jobs.append(job)
        }
        return jobs
    }
}
