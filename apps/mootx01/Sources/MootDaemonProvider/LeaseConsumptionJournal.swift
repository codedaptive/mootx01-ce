import Foundation

/// The durable single-use consumption journal (journal-first pattern).
public struct LeaseConsumptionJournal: Sendable {

    private let fileURL: URL

    /// - Parameter fileURL: `ProviderRootLayout.leaseJournal`.
    public init(fileURL: URL) {
        self.fileURL = fileURL
    }

    /// Whether `leaseIdentifier` is already recorded as consumed.
    ///
    /// Fail-closed: only a genuinely ABSENT
    /// journal answers "not consumed"; a journal that exists but cannot be
    /// opened or read is an unanswerable one-use question, and treating it as
    /// "not consumed" would let an I/O fault license a replay.
    public func contains(_ leaseIdentifier: UUID) throws -> Bool {
        // Full hygiene matrix on the READ (symlink, hard link, FIFO, parent
        // ownership/mode) — a journal that can be aliased or swapped is a
        // journal whose one-use answer can be forged.
        let bytes: [UInt8]
        do {
            guard let fd = try SecureFiles.openValidatedIfExists(fileURL, flags: O_RDONLY) else {
                return false
            }
            defer { close(fd) }
            bytes = try SecureFiles.readAll(fd: fd)
        } catch DaemonProviderError.hygieneViolation {
            throw DaemonProviderError.leaseInvalid(.journalUnavailable)
        }
        let target = Substring(leaseIdentifier.uuidString)
        return String(decoding: bytes, as: UTF8.self)
            .split(separator: "\n")
            .contains { $0 == target }
    }

    /// Durably record consumption: O_APPEND one line, then fsync — ORDERED
    /// BEFORE the lease is resolved into any capability, so a crash between
    /// record and resolution burns the lease rather than doubling it.
    public func recordConsumption(_ leaseIdentifier: UUID) throws {
        _ = try recordConsumptionIfAbsent(leaseIdentifier)
    }

    /// Atomically check and durably record one consumption under a single
    /// cross-process lock. Returns `false` when the identifier was already
    /// present. All enforcement callers must use this operation rather than
    /// composing `contains` and `recordConsumption`.
    public func recordConsumptionIfAbsent(_ leaseIdentifier: UUID) throws -> Bool {
        let fd: Int32
        do {
            fd = try SecureFiles.openValidated(fileURL, flags: O_RDWR | O_APPEND, create: true)
        } catch DaemonProviderError.hygieneViolation {
            throw DaemonProviderError.leaseInvalid(.journalUnavailable)
        }
        defer { close(fd) }

        var lockResult = flock(fd, LOCK_EX)
        while lockResult != 0 && errno == EINTR {
            lockResult = flock(fd, LOCK_EX)
        }
        guard lockResult == 0 else {
            throw DaemonProviderError.leaseInvalid(.journalUnavailable)
        }
        defer { _ = flock(fd, LOCK_UN) }

        guard lseek(fd, 0, SEEK_SET) >= 0 else {
            throw DaemonProviderError.leaseInvalid(.journalUnavailable)
        }
        let existing: [UInt8]
        do {
            existing = try SecureFiles.readAll(fd: fd)
        } catch {
            throw DaemonProviderError.leaseInvalid(.journalUnavailable)
        }
        let target = Substring(leaseIdentifier.uuidString)
        if String(decoding: existing, as: UTF8.self)
            .split(separator: "\n")
            .contains(where: { $0 == target }) {
            return false
        }

        let line = [UInt8]((leaseIdentifier.uuidString + "\n").utf8)
        var written = 0
        while written < line.count {
            let result = line.withUnsafeBufferPointer { buffer -> Int in
                write(fd, buffer.baseAddress! + written, line.count - written)
            }
            guard result > 0 else {
                throw DaemonProviderError.leaseInvalid(.journalUnavailable)
            }
            written += result
        }
        guard fsync(fd) == 0 else {
            throw DaemonProviderError.leaseInvalid(.journalUnavailable)
        }
        do {
            try SecureFiles.fsyncParentDirectory(of: fileURL)
        } catch {
            throw DaemonProviderError.leaseInvalid(.journalUnavailable)
        }
        return true
    }
}
