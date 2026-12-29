// ConvergeDebtLedger.swift
//
// The durable convergence debt record: `upgrade-owed.json` in the estate's
// directory (beside `estate.pid`). The Rust twin
// (apps/mootx01/rust/src/commands/converge_debt_ledger.rs) reads and writes
// the same file. The format is exact:
// `{"owed":{<step>:[<item>,...]},"version":1}`, compact, keys sorted, items
// ascending, no trailing newline.
//
// Every write goes to a temporary file in the same directory, is fsynced,
// renamed over the record and the directory fsynced, so a crash leaves
// either the old record or the new one, never a torn file.

import Foundation

struct ConvergeDebtLedger: ConvergeDebtRecording {
    static let fileName = "upgrade-owed.json"

    let fileURL: URL

    init(estateDirectory: URL) {
        fileURL = estateDirectory.appendingPathComponent(Self.fileName)
    }

    /// The record exists but cannot be read, or is not a version-1 debt record.
    struct Unreadable: Error, CustomStringConvertible {
        let reason: String
        var description: String { "\(ConvergeDebtLedger.fileName) is unreadable: \(reason)" }
    }

    private struct Record: Codable {
        let owed: [String: [String]]
        let version: Int
    }

    /// The debt by step; nil data (no file) owes nothing.
    static func decode(_ data: Data?) throws -> [String: Set<String>] {
        guard let data else { return [:] }
        let record: Record
        do { record = try JSONDecoder().decode(Record.self, from: data) }
        catch { throw Unreadable(reason: "\(error)") }
        guard record.version == 1 else { throw Unreadable(reason: "version \(record.version) is not 1") }
        return record.owed.mapValues(Set.init)
    }

    static func encode(_ owed: [String: Set<String>]) -> Data {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        // A record of strings and an integer always encodes.
        return (try? encoder.encode(Record(owed: owed.mapValues { $0.sorted() }, version: 1))) ?? Data()
    }

    func owed(_ step: String) throws -> Set<String> {
        try Self.decode(readFile())[step] ?? []
    }

    /// A malformed or unreadable record is replaced by this step's entry alone.
    func record(_ step: String, owes: Set<String>) throws {
        var all = (try? Self.decode(readFile())) ?? [:]
        all[step] = owes
        try store(Self.encode(all))
    }

    /// Removes the file when no step is left, or when the record is malformed or unreadable.
    func clear(_ step: String) throws {
        guard var all = try? Self.decode(readFile()) else { return try remove() }
        guard all.removeValue(forKey: step) != nil else { return }
        if all.isEmpty { try remove() } else { try store(Self.encode(all)) }
    }

    /// The record's bytes; nil only when the file does not exist, any other failure is Unreadable.
    private func readFile() throws -> Data? {
        let fd = open(fileURL.path, O_RDONLY)
        guard fd >= 0 else {
            let code = errno
            if code == ENOENT { return nil }
            throw Self.unreadable(code)
        }
        defer { close(fd) }
        var data = Data()
        var buffer = [UInt8](repeating: 0, count: 64 * 1024)
        while true {
            let count = read(fd, &buffer, buffer.count)
            if count == 0 { return data }
            if count < 0 {
                let code = errno
                if code == EINTR { continue }
                // A directory opens and then fails here with EISDIR.
                throw Self.unreadable(code)
            }
            data.append(buffer, count: count)
        }
    }

    /// strerror text, matching the Rust twin's io::Error without its os error suffix.
    private static func unreadable(_ code: Int32) -> Unreadable {
        Unreadable(reason: String(cString: strerror(code)))
    }

    private func store(_ data: Data) throws {
        let directory = fileURL.deletingLastPathComponent()
        let temporary = directory.appendingPathComponent(".\(Self.fileName).\(UUID().uuidString).tmp")
        let fd = open(temporary.path, O_WRONLY | O_CREAT | O_EXCL, 0o600)
        guard fd >= 0 else { throw Self.posixError() }
        do {
            defer { close(fd) }
            try Self.writeAll(data, to: fd)
            guard fsync(fd) == 0 else { throw Self.posixError() }
        } catch {
            unlink(temporary.path)
            throw error
        }
        guard rename(temporary.path, fileURL.path) == 0 else {
            let failure = Self.posixError()
            unlink(temporary.path)
            throw failure
        }
        try Self.syncDirectory(directory)
    }

    private func remove() throws {
        guard unlink(fileURL.path) == 0 || errno == ENOENT else { throw Self.posixError() }
        try Self.syncDirectory(fileURL.deletingLastPathComponent())
    }

    private static func writeAll(_ data: Data, to fd: Int32) throws {
        try data.withUnsafeBytes { buffer in
            var offset = 0
            while offset < buffer.count {
                let written = write(fd, buffer.baseAddress?.advanced(by: offset), buffer.count - offset)
                if written < 0 {
                    if errno == EINTR { continue }
                    throw posixError()
                }
                offset += written
            }
        }
    }

    private static func syncDirectory(_ directory: URL) throws {
        let fd = open(directory.path, O_RDONLY)
        guard fd >= 0 else { throw posixError() }
        defer { close(fd) }
        guard fsync(fd) == 0 else { throw posixError() }
    }

    private static func posixError() -> POSIXError {
        POSIXError(POSIXErrorCode(rawValue: errno) ?? .EIO)
    }
}
