// MultiEstateMountSkipReportTests.swift
//
// The CLI's skip reporters, on stderr and in the platform log (R-301, MOOTX01_CLI_SPEC § 5.17).
// Swift port, integration target. The unit target's `MultiEstateMountSkipReportTests` pins
// the builder's four hint shapes and the path redaction directly; this suite pins the report
// functions.

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import MootEstateOpen
import MootInstallerCore
import Mootx01TestSupport
@testable import mootx01

// MARK: - The skip line and its report

/// The CLI's skip reporters, including the runtime's log-only callback. No
/// serve runs. Stderr is captured through the CLI's writer seam for each call's task
/// tree, so the suite runs in parallel with the others.
@Suite("MultiEstateMount: the skip line has one builder and one report, on stderr and in the platform log", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct MultiEstateMountSkipReportTests {

    @Test("a runtime skip report writes exactly one warning-level platform-log entry: the line as its private field, and its public text with the mount's paths and path-shaped words redacted")
    func runtimeSkipReporterWritesOnlyOneRedactedWarning() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        // The directory is listed before the database path, which sits under it, so only a
        // longest-first replacement leaves no `/` behind.
        let directory = "/tmp/Client Acme Merger/alpha"
        let database = "\(directory)/estate.sqlite"
        let line = "mootx01 serve: mount 'alpha' skipped: \(database).pre-encryption holds an estate; key db.key. lives in \(directory); run `mootx01 db unmount alpha`."
        let privatePaths = [directory, database]
        let recorder = PlatformLogRecorder()
        let (_, stderr) = try await MultiEstateMountCloseFailureTests.capturingStderr(in: scratch) {
            ServeMounts.$platformLogSink.withValue({ recorder.record($0) }) {
                ServeMounts.reportRuntimeSkipped(line, privatePaths: privatePaths)
            }
        }
        #expect(stderr.isEmpty, "the provider owns stderr; its callback must not print again: \(stderr)")
        let publicText = "mootx01 serve: mount 'alpha' skipped: [private-path].pre-encryption holds an estate; key [private-path] lives in [private-path]; run `mootx01 db unmount alpha`."
        #expect(recorder.value == [.init(level: .warning, publicMessage: publicText, privateMessage: line)],
                "one warning carries the line as private and the redacted line as public: \(recorder.value)")
        for fragment in ["/", "Client", "Acme", "Merger", "estate.sqlite", "db.key"] {
            #expect(!recorder.value.contains { $0.publicMessage.contains(fragment) },
                    "the public text has no \(fragment.debugDescription): \(recorder.value)")
        }
    }

    @Test("the report writes one warning-level platform-log entry: the skip line as its private field, the line with its paths redacted as its public text")
    func reportWritesTheSameTextAsAWarning() {
        let recorder = PlatformLogRecorder()
        ServeMounts.$platformLogSink.withValue({ recorder.record($0) }) {
            ServeMounts.reportSkipped(
                name: "ghost", reason: ServeMounts.unregisteredReason(name: "ghost"), hint: .none,
                privatePaths: [])
            ServeMounts.reportSkipped(
                name: "alpha", reason: ServeMounts.liveResidentReason, hint: .unmount,
                privatePaths: ["/Users/alice/estates/alpha/estate.sqlite", "/Users/alice/estates/alpha"])
            ServeMounts.reportSkipped(
                name: "bare",
                reason: ServeMounts.missingEstateReason(directory: URL(fileURLWithPath: "/Users/alice/Client Acme/bare")),
                hint: .unmountAndDropArgument,
                privatePaths: ["/Users/alice/Client Acme/bare/estate.sqlite", "/Users/alice/Client Acme/bare"])
        }
        let ghost = "mootx01 serve: mount 'ghost' skipped: no estate named 'ghost' is registered."
        let alpha = "mootx01 serve: mount 'alpha' skipped: a live resident already serves it; run `mootx01 db unmount alpha`."
        let bare = "mootx01 serve: mount 'bare' skipped: no estate at /Users/alice/Client Acme/bare; run `mootx01 db unmount bare` and remove `--mount bare` from the command."
        #expect(recorder.value == [
            .init(level: .warning, publicMessage: ghost, privateMessage: ghost),
            .init(level: .warning, publicMessage: alpha, privateMessage: alpha),
            .init(level: .warning,
                  publicMessage: "mootx01 serve: mount 'bare' skipped: no estate at [private-path]; run `mootx01 db unmount bare` and remove `--mount bare` from the command.",
                  privateMessage: bare),
        ])
    }

    /// A mount's directory reached through a symbolic link can be
    /// printed under its resolved spelling. `privatePaths(of:)` carries that spelling too, so a
    /// resolved path with spaces in it is replaced whole and leaves no fragment, for the
    /// directory and for the database path. stderr keeps the line as written.
    @Test("a mount whose directory is reached through a symbolic link leaves no fragment of its resolved path, spaces and all, in the public text")
    func symlinkedDirectoryLeavesNoFragmentOfTheResolvedPath() throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("serve-symlink-\(UUID().uuidString)", isDirectory: true)
        let target = root.appendingPathComponent("Client Acme Merger/vault", isDirectory: true)
        try FileManager.default.createDirectory(at: target, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        #expect(FileManager.default.createFile(
            atPath: target.appendingPathComponent("estate.sqlite").path, contents: Data()))
        let link = root.appendingPathComponent("lab-link", isDirectory: true)
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: target)
        let record = EstateRecord(name: "lab", directory: link)
        let resolvedDirectory = record.directory.resolvingSymlinksInPath()
        let resolvedDatabase = record.databaseURL.resolvingSymlinksInPath()
        #expect(resolvedDirectory.path != record.directory.path
                    && resolvedDirectory.path.contains("Client Acme Merger"),
                "the link resolves to another spelling, with spaces: \(resolvedDirectory.path)")
        let paths = ServeMounts.privatePaths(of: record)

        for (reason, expected) in [
            (ServeMounts.missingEstateReason(directory: resolvedDirectory),
             "mootx01 serve: mount 'lab' skipped: no estate at [private-path]; run `mootx01 db unmount lab`."),
            ("\(resolvedDatabase.path).pre-encryption holds an estate",
             "mootx01 serve: mount 'lab' skipped: [private-path].pre-encryption holds an estate; run `mootx01 db unmount lab`."),
        ] {
            let line = ServeMounts.skippedLine(name: "lab", reason: reason, hint: .unmount)
            #expect(line.contains("Client Acme Merger"), "the stderr line keeps the resolved path: \(line)")
            let text = ServeMounts.publicLogText(line, privatePaths: paths)
            for fragment in ["/", "Client", "Acme", "Merger", "vault", root.lastPathComponent] {
                #expect(!text.contains(fragment), "the public text leaks \(fragment.debugDescription): \(text)")
            }
            #expect(text == expected)
        }
    }

    @Test("a runtime skip report of a known path the producer prints quoted writes one warning: the line byte for byte as its private field, its public field with no fragment of the path, and nothing on stderr")
    func runtimeSkipReporterRedactsRenderedPathsWithoutChangingPrivateText() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        for vector in SkipReportRenderedPathVectors.cases {
            let refusal = ServeCommand.EstateFormatRefusal(
                databasePath: vector.database, error: .storage(reason: "stamp read failed"))
            let line = ServeMounts.skippedLine(name: "lab", reason: refusal.description, hint: .unmount)
            let recorder = PlatformLogRecorder()
            let (_, stderr) = try await MultiEstateMountCloseFailureTests.capturingStderr(in: scratch) {
                ServeMounts.$platformLogSink.withValue({ recorder.record($0) }) {
                    ServeMounts.reportRuntimeSkipped(line, privatePaths: [vector.directory, vector.database])
                }
            }
            #expect(stderr.isEmpty, "the provider owns stderr; its callback must not print again: \(stderr)")
            #expect(recorder.value == [.init(level: .warning, publicMessage: vector.publicText, privateMessage: line)],
                    "one warning carries the line as private and the redacted line as public: \(recorder.value)")
            for fragment in ["/", "\\", "Client", "Secret", "Acme", "Merger", "estate.sqlite"] {
                #expect(!recorder.value.contains { $0.publicMessage.contains(fragment) },
                        "the public text has no \(fragment.debugDescription): \(recorder.value)")
            }
        }
    }
}
#endif
