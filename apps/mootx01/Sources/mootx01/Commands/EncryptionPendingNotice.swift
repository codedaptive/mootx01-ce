// EncryptionPendingNotice.swift
//
// The encryption-pending notice (MOOTX01_CLI_SPEC § 5.9): a registered SQLite estate whose file is still plaintext
// while a key exists for it. `mootx01 upgrade` encrypts it with that key. The
// open stays plaintext, because GeniusLocusKit's posture decides that, so the
// notice only says what the next upgrade will do.
//
// `db list` and `db open` print it on stdout, and a failed check becomes a
// warning on stderr. `serve`, `drain` and `dream` print it on stderr. The check
// is read-only: GeniusLocusKit's predicate never creates a key. For a Swift
// estate it reads the Keychain item to confirm that a well-formed key exists. It
// does not write to the Keychain, and it does not open the estate with the key.

import GeniusLocusKit

enum EncryptionPendingNotice {

    /// The check. `EstateOpenPosture.encryptionPending(for:)` is the default. A
    /// unit test cannot provision a real Keychain key for a plaintext file, so
    /// the tests pass their own probe.
    typealias Probe = (EstateRecord) throws -> Bool

    /// What `db list` and `db open` write for one estate.
    struct DbReport: Equatable {
        /// The stdout line, or nil when nothing is pending.
        let stdout: String?
        /// The stderr warning, or nil when the check succeeded.
        let stderr: String?
    }

    /// The `db list` and `db open` output for `record`. `indent` is the whitespace
    /// before the stdout line: four spaces under a `db list` row, none for
    /// `db open`. A check that throws becomes a warning, and the command goes on.
    static func dbReport(
        for record: EstateRecord,
        indent: String,
        probe: Probe = EstateOpenPosture.encryptionPending(for:)
    ) -> DbReport {
        do {
            guard try probe(record) else { return DbReport(stdout: nil, stderr: nil) }
            return DbReport(stdout: indent + EstateOpenPosture.encryptionPendingNotice, stderr: nil)
        } catch {
            return DbReport(
                stdout: nil,
                stderr: "warning: could not check encryption posture for '\(record.name)': \(error)")
        }
    }

    /// The stderr lines `command` (`serve`, `drain` or `dream`) logs for `record`.
    /// Empty when nothing is pending. A check that throws is reported and the
    /// command goes on, because the posture resolve has already decided the open.
    static func commandLines(
        command: String,
        for record: EstateRecord,
        probe: Probe = EstateOpenPosture.encryptionPending(for:)
    ) -> [String] {
        do {
            guard try probe(record) else { return [] }
            return ["mootx01 \(command): \(EstateOpenPosture.encryptionPendingNotice)"]
        } catch {
            return ["mootx01 \(command): could not check encryption pending: \(error)"]
        }
    }
}
