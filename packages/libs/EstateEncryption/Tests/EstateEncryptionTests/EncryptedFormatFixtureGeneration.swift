// EncryptedFormatFixtureGeneration.swift
//
// Writes this port's encrypted-format fixture pair, swift/estate.sqlite and
// swift/export.sqlite, under conformance/fixtures/encrypted-format/ at the zone root. The
// fixture directory's README.md defines the inputs. The checks that read the pairs are in
// EncryptedFormatFixtureTests.swift.
//
// Runs only with ESTATE_ENCRYPTION_WRITE_FIXTURES=1; otherwise the suite is disabled:
//
//   ESTATE_ENCRYPTION_WRITE_FIXTURES=1 make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--filter EncryptedFormatFixtureGeneration"

import EstateEncryption
import EstateEncryptionTestSupport
import Foundation
import SQLCipher
import Testing

private typealias Migrator = EstateEncryptionMigrator

/// Copies one built file over its fixture. A `-wal`, `-shm` or `-journal` sibling beside the
/// fixture is a leftover from an earlier run. The generator refuses to write past it, because the
/// committed fixture must be a single file.
private func install(_ built: URL, at fixture: URL) throws {
    for suffix in ["-wal", "-shm", "-journal"] {
        try #require(
            !FileManager.default.fileExists(atPath: fixture.path + suffix),
            "\(fixture.lastPathComponent)\(suffix) exists beside the fixture: remove it, then regenerate")
    }
    if FileManager.default.fileExists(atPath: fixture.path) {
        try FileManager.default.removeItem(at: fixture)
    }
    try FileManager.default.copyItem(at: built, to: fixture)
}

/// Writes this port's pair. It runs only with `ESTATE_ENCRYPTION_WRITE_FIXTURES=1`; otherwise the
/// suite is reported as disabled and nothing is written.
@Suite(
    "Encrypted-format fixture generation (writes the swift/ pair)",
    .enabled(
        if: ProcessInfo.processInfo.environment["ESTATE_ENCRYPTION_WRITE_FIXTURES"] == "1",
        "set ESTATE_ENCRYPTION_WRITE_FIXTURES=1 to write the swift/ fixture pair"))
struct EncryptedFormatFixtureGeneration {

    /// Builds `source.sql` twice in a temporary directory. The first build is exported to
    /// `export.sqlite`. The second is migrated in place to `estate.sqlite`, with a daemon that is
    /// not running and the retain-original trash, so the original stays in the temporary
    /// directory and never reaches the system Trash. The plaintext source must render to
    /// expected-content.txt before anything is written. Both results are then installed under
    /// `swift/`.
    @Test("writes swift/estate.sqlite and swift/export.sqlite from source.sql")
    func writeSwiftPair() throws {
        let inputs = try loadInputs()
        let work = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: work) }

        let source = work.appendingPathComponent("source.sqlite")
        try buildSource(at: source, sourceSQL: inputs.sourceSQL)
        let rendered = try renderSource(source, queries: inputs.queries)
        try #require(
            Data(rendered.utf8) == inputs.expectedContent,
            "the plaintext source does not render to expected-content.txt: nothing was written")

        let exportCopy = work.appendingPathComponent("export.sqlite")
        try Migrator.exportEncryptedCopy(from: source, to: exportCopy, key: inputs.key)

        let estate = work.appendingPathComponent("estate.sqlite")
        try buildSource(at: estate, sourceSQL: inputs.sourceSQL)
        _ = try Migrator.migrate(
            estateURL: estate, key: inputs.key,
            daemon: Migrator.DaemonControl.none, trash: Migrator.retainOriginal)

        let swiftDirectory = fixtureRoot.appendingPathComponent("swift", isDirectory: true)
        try FileManager.default.createDirectory(at: swiftDirectory, withIntermediateDirectories: true)
        try install(estate, at: swiftDirectory.appendingPathComponent("estate.sqlite"))
        try install(exportCopy, at: swiftDirectory.appendingPathComponent("export.sqlite"))
    }
}
