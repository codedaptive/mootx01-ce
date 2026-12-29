// RefusedJobLog.swift
//
// The log lines a drain writes for a job it refuses to decode
// (QUEUEKIT_SPEC B-6, ruling R-68): one per refused file retired to done/
// or whose retirement move fails, except ENOENT when the source is gone
// (another drainer retired it). One per refused PersistenceKit row retired
// or whose retire matched no row. Rust
// writes the same text to stderr after a `[QueueKit]` prefix
// (rust/src/refused_log.rs).

import Foundation
import os

/// Logs a refused file's retirement or failed retirement move, except ENOENT
/// when the source is gone (another drainer retired it), or a claimed row's
/// refusal (QUEUEKIT_SPEC B-6). A line identifies the
/// file or job id, never its content: a refused job holds whatever its
/// writer put there. The name is escaped (`escapedName`), so a file name or
/// stored id holding a newline or forged text cannot write a second line;
/// the line is logged public.
enum RefusedJobLog {
    /// Receives every line written on this task, beside the log. Nil in the
    /// product; a test binds it with `$tap.withValue` to read the lines a
    /// drain writes.
    @TaskLocal static var tap: (@Sendable (String) -> Void)?

    private static let logger = Logger(subsystem: "com.mootx01.kit", category: "QueueKit")

    /// The name as a line writes it: each Unicode scalar in
    /// `A-Z a-z 0-9 . _ -` as itself, any other as `\u{hex}`. A file name
    /// QueueKit writes is `<hlc>-<stream>-<job id>`, so it is escaped where its
    /// stream name or a caller-supplied job id holds another character; a
    /// stored row id is escaped by the same rule.
    static func escapedName(_ name: String) -> String {
        var out = ""
        for scalar in name.unicodeScalars {
            switch scalar {
            case "A"..."Z", "a"..."z", "0"..."9", ".", "_", "-":
                out.unicodeScalars.append(scalar)
            default:
                out += "\\u{\(String(scalar.value, radix: 16))}"
            }
        }
        return out
    }

    /// The text of the line for a retired job file.
    static func line(file name: String) -> String {
        "retired refused job file to done/: \(escapedName(name))"
    }

    /// The text for a refused file whose retirement move failed: EEXIST
    /// names the occupied done/ path; other errors include the supplied errno.
    static func line(notRetired name: String, errno: Int32) -> String {
        if errno == EEXIST {
            return "refused job file not retired: done/ already holds \(escapedName(name))"
        }
        return "refused job file not retired: move to done/ failed (errno \(errno)) for \(escapedName(name))"
    }

    /// The text of the line for a refused PersistenceKit row. `id` is the
    /// row's stored id when it is text, escaped; nil (NULL or a non-text
    /// value) prints the fixed `(id not text)`, which no escaped id can equal
    /// because escaping writes `(` and space as `\u{..}`. `retired` is whether
    /// the guarded retire update matched a row.
    static func line(row id: String?, retired: Bool) -> String {
        let shown = id.map(escapedName) ?? "(id not text)"
        return retired
            ? "drain refused job \(shown): stored row does not decode (decodingFailed); retired as done/blocked"
            : "drain refused job \(shown): stored row does not decode (decodingFailed); the retire matched no row, so it stays in cur"
    }

    /// Write one line for the retired file `name` to the log (error level)
    /// and to `tap`.
    static func write(file name: String) {
        let text = line(file: name)
        logger.error("\(text, privacy: .public)")
        tap?(text)
    }

    /// Write one line for a refused file whose move to done/ failed to the
    /// log (error level) and to `tap`. Callers keep ENOENT silent only when
    /// the source is gone (another drainer retired it).
    static func write(notRetired name: String, errno: Int32) {
        let text = line(notRetired: name, errno: errno)
        logger.error("\(text, privacy: .public)")
        tap?(text)
    }

    /// Write one line for a refused PersistenceKit row to the log and to
    /// `tap`: error level when the retire matched a row, fault level when it
    /// matched none, so the row is still in "cur".
    static func write(row id: String?, retired: Bool) {
        let text = line(row: id, retired: retired)
        if retired {
            logger.error("\(text, privacy: .public)")
        } else {
            logger.fault("\(text, privacy: .public)")
        }
        tap?(text)
    }
}
