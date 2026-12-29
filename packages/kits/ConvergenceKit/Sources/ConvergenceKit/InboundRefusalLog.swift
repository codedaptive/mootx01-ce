import Foundation
import os

/// One log line per refused inbound record (CONVERGENCEKIT_SPEC B-18). An
/// engine that counts an inbound record as a conflict and moves
/// past it writes one line naming the record's table, its key and a fixed reason.
/// The line never carries a column value or the underlying error's text: a
/// refusal's detail can hold what the peer sent (a type mismatch names the value
/// it could not read). Only strings this device vouches for reach the line, so
/// it is logged public: a table the manifest declares (any other name arrived
/// from the peer and is written as `<unknown len=N>`, `tableLabel`), a parsed row
/// key in lower case, or a fixed placeholder. A peer therefore cannot put a
/// newline or forged text in the log. The Rust port writes the same line
/// (`rust/src/federation/log_refused_record.rs`).
package enum InboundRefusalLog {
    /// Receives every line written on this task, beside the log. Nil in the
    /// product; a test binds it with `$tap.withValue` to read the lines an
    /// engine call writes.
    @TaskLocal package static var tap: (@Sendable (String) -> Void)?

    /// The table as the line names it: the name when this device's manifest
    /// declares it, otherwise only its length in Unicode scalars (the count the
    /// Rust port's `chars().count()` gives, so both ports print the same N).
    package static func tableLabel(_ table: String, declared: Bool) -> String {
        declared ? table : "<unknown len=\(table.unicodeScalars.count)>"
    }

    /// The text of one refusal line.
    package static func line(table: String, key: String, reason: String) -> String {
        "refused inbound record: table=\(table) key=\(key) (\(reason))"
    }

    /// Write one refusal line to `logger` (error level) and to `tap`.
    package static func write(table: String, key: String, reason: String, to logger: Logger) {
        let text = line(table: table, key: key, reason: reason)
        logger.error("\(text, privacy: .public)")
        tap?(text)
    }
}
