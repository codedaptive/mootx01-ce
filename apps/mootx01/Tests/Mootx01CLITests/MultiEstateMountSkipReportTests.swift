// MultiEstateMountSkipReportTests.swift
//
// The skip line's pure functions (R-301, MOOTX01_CLI_SPEC § 5.17), Swift port: the
// builder's hints, the typed reasons, a runtime mount's provenance and the path redaction
// of the public platform-log text. No serve, catalog, disk or stderr.

#if os(macOS)
import Foundation
import Testing
import GeniusLocusKit
import Mootx01TestSupport
@testable import mootx01

/// The skip-line builder, its reasons, runtime provenance and the path redaction, called as
/// the pure functions they are. Nothing here touches a process-wide seam, so the suite needs
/// no serial parent. The cases that capture stderr or write temp files stay in the integration
/// target's `MultiEstateMountSkipReportTests`.
@Suite("MultiEstateMount: the skip line has one builder and one report, on stderr and in the platform log")
struct MultiEstateMountSkipReportTests {

    @Test("a recorded-only mount's line ends with the db unmount hint; a --mount-only mount's with the argument to drop; a mount that is both, with both")
    func hintsNameTheCommandThatClearsTheProblem() {
        #expect(ServeMounts.skippedLine(name: "alpha", reason: "a live resident already serves it", hint: .unmount)
                == "mootx01 serve: mount 'alpha' skipped: a live resident already serves it; run `mootx01 db unmount alpha`.")
        #expect(ServeMounts.skippedLine(name: "alpha", reason: "a live resident already serves it", hint: .dropArgument)
                == "mootx01 serve: mount 'alpha' skipped: a live resident already serves it; remove `--mount alpha` from the command.")
        #expect(ServeMounts.skippedLine(name: "alpha", reason: "a live resident already serves it", hint: .unmountAndDropArgument)
                == "mootx01 serve: mount 'alpha' skipped: a live resident already serves it; run `mootx01 db unmount alpha` and remove `--mount alpha` from the command.")
        #expect(ServeMounts.SkipHint(recorded: true, flagged: false) == .unmount)
        #expect(ServeMounts.SkipHint(recorded: false, flagged: true) == .dropArgument)
        #expect(ServeMounts.SkipHint(recorded: true, flagged: true) == .unmountAndDropArgument)
    }

    // The site that uses `.none` (a recorded name the catalog no longer registers) cannot be
    // reached through a serve today: `EstateCatalog.load` refuses a mounted name that is not
    // registered. So the case is tested here, at the builder; the integration suite of the
    // same name tests the report.
    @Test("a recorded name the catalog no longer registers gets no hint: the line ends with the typed message and a period")
    func unregisteredRecordedMountHasNoHint() {
        let reason = ServeMounts.unregisteredReason(name: "ghost")
        #expect(ServeMounts.skippedLine(name: "ghost", reason: reason, hint: .none)
                == "mootx01 serve: mount 'ghost' skipped: no estate named 'ghost' is registered.")
    }

    @Test("a duplicate open reports one canonical text, for the default estate and for a second mount of it; any other open failure keeps its own text")
    func runtimeDuplicateReasonsUseCanonicalText() throws {
        let served = try #require(UUID(uuidString: "6F1C2A3B-4D5E-4F60-8192-A3B4C5D6E7F8"))
        let otherEstate = try #require(UUID(uuidString: "0A1B2C3D-4E5F-4071-8293-A4B5C6D7E8F9"))
        let canonical = "estate 6f1c2a3b-4d5e-4f60-8192-a3b4c5d6e7f8 is already served; an estate is served once"
        let duplicate = GeniusLocusKitError.duplicateEstate(estateUUID: served)
        let otherError = GeniusLocusKitError.underlyingEstateFailure(reason: "boom")

        #expect(ServeMounts.openFailureReason(error: duplicate, servedEstateUUID: served) == canonical,
                "the default estate's duplicate open has the canonical text")
        #expect(ServeMounts.openFailureReason(error: duplicate, servedEstateUUID: otherEstate) == canonical,
                "a second mount of one estate has the same canonical text")
        #expect(ServeMounts.openFailureReason(error: otherError, servedEstateUUID: served) == "\(otherError)",
                "a non-duplicate open failure is reported as the error itself")
    }

    @Test("a mount's provenance is the origin it was applied under: recorded, named by --mount at its own position, or both")
    func runtimeMountProvenancePreservesAppliedOriginAndOriginalPosition() {
        let rawArguments = ["main/", "alpha/", "alpha"]
        #expect(ServeMounts.runtimeProvenance(name: "alpha", recorded: true, rawArguments: []) == .recorded(name: "alpha"),
                "a recorded mount that no --mount argument names is recorded")
        #expect(ServeMounts.runtimeProvenance(name: "alpha", recorded: false, rawArguments: rawArguments)
                == .commandLine(argument: "alpha/", position: 2),
                "a --mount-only mount is named by the first argument that resolves to it, at its 1-based position")
        #expect(ServeMounts.runtimeProvenance(name: "alpha", recorded: true, rawArguments: rawArguments)
                == .recordedAndCommandLine(name: "alpha", argument: "alpha/", position: 2),
                "a recorded mount that --mount also names carries both origins")
    }

    @Test("a mount with no origin has none: the catalog does not record it and no --mount argument names it, and an argument naming another mount does not count")
    func runtimeMountProvenanceIsNoneWithoutAnOrigin() {
        #expect(ServeMounts.runtimeProvenance(name: "alpha", recorded: false, rawArguments: []) == nil,
                "no origin is made up for a mount that neither the catalog records nor --mount names")
        #expect(ServeMounts.runtimeProvenance(name: "alpha", recorded: false, rawArguments: ["work"]) == nil,
                "an argument that names another mount is not an origin for alpha")
    }

    /// The redaction vectors both ports pin (input -> output). The Rust port's
    /// `redact_private_metadata` test (`platform_log.rs`) carries the same list. In order: the
    /// Rust port's original vector; then one case per rule: `db.key` in any ASCII case, a drive
    /// (an ASCII letter then `:`), whitespace runs collapsed, control characters in a kept word
    /// replaced by `_`, relative and backslash paths, empty input; then the punctuation rule:
    /// `db.key` and a drive are tested with the word's leading and trailing ASCII punctuation
    /// trimmed (a drive with its leading punctuation trimmed only, since its `:` is ASCII
    /// punctuation), a redacted word loses its punctuation with it, and a kept word keeps its
    /// punctuation.
    static let redactionVectors: [(input: String, output: String)] = [
        ("catalog failed at /Users/alice/Private/estate and C:\\Users\\alice\\db.key",
         "catalog failed at [private-path] and [private-path]"),
        ("key DB.Key and db.keys", "key [private-path] and db.keys"),
        ("drive c: and 1: and é:", "drive [private-path] and 1: and é:"),
        ("  a\t\tb\n c  ", "a b c"),
        ("a\u{0}b x\u{7F}", "a_b x_"),
        ("relative/dir and back\\slash", "[private-path] and [private-path]"),
        ("", ""),
        ("x db.key.", "x [private-path]"),
        ("`db.key` (db.key) db.key; \"DB.KEY\":", "[private-path] [private-path] [private-path] [private-path]"),
        ("(c: [d:", "[private-path] [private-path]"),
        ("db.keys. kept. ... (x) [private-path];", "db.keys. kept. ... (x) [private-path];"),
    ]

    /// The public-text vectors both ports pin (line, the mount's own paths -> output): every
    /// occurrence of each of the mount's paths is replaced by `[private-path]`, the longest
    /// first, and then the word pass above runs. A path with spaces leaves no fragment; a
    /// file under the directory goes whole in the word pass; an empty path is ignored; with
    /// no paths the word pass alone runs.
    static let publicTextVectors: [(line: String, paths: [String], output: String)] = [
        ("mootx01 serve: mount 'lab' skipped: no estate at /x/Client Acme Merger/lab; remove `--mount lab` from the command.",
         ["/x/Client Acme Merger/lab/estate.sqlite", "/x/Client Acme Merger/lab"],
         "mootx01 serve: mount 'lab' skipped: no estate at [private-path]; remove `--mount lab` from the command."),
        // A quoted Debug field from the producer: its quotes go with the path (S-275).
        ("cannot open SQLite estate at \"/x/Client Acme Merger/lab/estate.sqlite\": estate-format store",
         ["/x/Client Acme Merger/lab", "/x/Client Acme Merger/lab/estate.sqlite"],
         "cannot open SQLite estate at [private-path]: estate-format store"),
        ("manifest /x/Client Acme Merger/lab/estate.json is not JSON",
         ["/x/Client Acme Merger/lab/estate.sqlite", "/x/Client Acme Merger/lab"],
         "manifest [private-path] is not JSON"),
        ("/p q/r and /p q/r", ["/p q/r"], "[private-path] and [private-path]"),
        ("no estate at /a b/c", [], "no estate at [private-path] [private-path]"),
        ("a b", [""], "a b"),
    ]

    @Test("the public log text redacts path-shaped words exactly as the Rust port's redact_private_metadata does, after the mount's own paths")
    func redactionMatchesTheRustPort() {
        for vector in Self.redactionVectors {
            #expect(ServeMounts.redactPrivateMetadata(vector.input) == vector.output,
                    "redactPrivateMetadata(\(vector.input.debugDescription))")
        }
        for vector in Self.publicTextVectors {
            #expect(ServeMounts.publicLogText(vector.line, privatePaths: vector.paths) == vector.output,
                    "publicLogText(\(vector.line.debugDescription), \(vector.paths))")
        }
    }

    @Test("a known path the producer prints quoted and escaped is replaced whole before the word pass; a literal known path and a control character in a kept word are handled as before")
    func renderedKnownPathsAreRedactedBeforeTheWordPass() {
        for vector in SkipReportRenderedPathVectors.cases {
            let refusal = ServeCommand.EstateFormatRefusal(
                databasePath: vector.database, error: .storage(reason: "stamp read failed"))
            let line = ServeMounts.skippedLine(name: "lab", reason: refusal.description, hint: .unmount)
            #expect(refusal.description.contains(vector.database.debugDescription),
                    "fixture: the producer renders the database path with debugDescription: \(refusal.description)")
            #expect(ServeMounts.publicLogText(line, privatePaths: [vector.directory, vector.database, vector.database, ""])
                        == vector.publicText,
                    "the rendered path is replaced whole: \(line.debugDescription)")
        }

        // A literal known path keeps its replacement: its control characters and quotes go with it.
        let tabbed = "/tmp/Client\tSecret\nMerger/lab/estate.sqlite"
        let quoted = "/tmp/Client \"X\" Secret Merger/lab/estate.sqlite"
        for (path, directory) in [(tabbed, "/tmp/Client\tSecret\nMerger/lab"),
                                  (quoted, "/tmp/Client \"X\" Secret Merger/lab")] {
            let line = ServeMounts.skippedLine(name: "lab", reason: "no estate at \(path)", hint: .dropArgument)
            #expect(ServeMounts.publicLogText(line, privatePaths: [directory, path, ""])
                        == "mootx01 serve: mount 'lab' skipped: no estate at [private-path]; remove `--mount lab` from the command.",
                    "a literal known path is replaced whole: \(line.debugDescription)")
        }

        // A control character in a kept word is replaced by `_`, as before.
        let kept = ServeMounts.skippedLine(name: "lab", reason: "estate\u{1}locked", hint: .dropArgument)
        #expect(ServeMounts.publicLogText(kept, privatePaths: [])
                    == "mootx01 serve: mount 'lab' skipped: estate_locked; remove `--mount lab` from the command.",
                "a control character in a kept word is replaced by _: \(kept.debugDescription)")
    }
}
#endif
