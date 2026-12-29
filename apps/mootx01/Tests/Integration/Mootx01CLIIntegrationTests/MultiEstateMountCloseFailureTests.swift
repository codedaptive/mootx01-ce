// MultiEstateMountCloseFailureTests.swift
//
// `ServeCommand.openAndWire` attempts to close an estate the kit admitted when a later step
// throws, so a skipped mount can release its handle while the serve carries on. If the close
// itself fails, the failure is printed on stderr, one line naming the
// estate, and the open's own error is still the one thrown (MOOTX01_CLI_SPEC § 5.17). Swift
// port.
//
// The test drives `openAndWire` directly. Its `afterOpen` hook closes the handle the kit has
// just admitted, so the first wiring step throws (the handle is no longer open) and the close
// `openAndWire` then makes fails too (`GeniusLocusKitError.estateNotOpen`). Stderr is captured
// through the CLI's writer seam for the call's task tree, as `MultiEstateMountCLI.run` does,
// so the suite runs in parallel with the others.

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
import Mootx01TestSupport
@testable import mootx01

@Suite("MultiEstateMount: a close that fails after a failed open is reported on stderr, not discarded", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct MultiEstateMountCloseFailureTests {

    /// Run `body` and return what the mootx01 module wrote to stderr in its task tree
    /// (`MultiEstateMountCLI.capturingOutput`) with the body's result. `scratch` is the
    /// test's scratch area; nothing is written to it.
    static func capturingStderr<T>(in scratch: MultiEstateMountScratch,
                                   _ body: () async throws -> T) async throws -> (T, String) {
        let captured = try await MultiEstateMountCLI.capturingOutput(body)
        return (captured.result, captured.stderr)
    }

    // slow: a new SQLite estate is created and opened in the kit (measured 7.9 s, most of it
    // the process's first kit open), before the wiring step fails.
    @Test("a close that fails after a failed wiring step is printed on stderr naming the estate, and the open's error is still thrown")
    func closeFailureAfterAFailedOpenIsPrinted() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let record = try #require(try scratch.load().record(named: "alpha"))
        let resolved = try ServeCommand.resolveAtRestPosture(for: record)
        let kit = GeniusLocusKit()

        let (thrown, stderr) = try await Self.capturingStderr(in: scratch) { () async throws -> String? in
            // The new estate's token is minted from its path before the storage opens it.
            let newDatabase = try ServeCommand.mintNewEstateDatabase(for: record)
            // The kit's close in `afterOpen` closes this storage with the estate.
            let storage = try ServeCommand.openSQLiteStorage(
                for: record, encryption: resolved.encryption, residency: FormatStampFixture.residency())
            do {
                _ = try await FormatStampFixture.withSubjectRiderOff {
                    try await ServeCommand.openAndWire(
                        kit: kit, estate: record, storage: storage, owner: FormatStampFixture.owner(),
                        identityKeyStore: InMemoryEstateIdentityKeyStore(), registered: false,
                        newDatabase: newDatabase, posture: .live, encryption: resolved.encryption,
                        declaration: resolved.declaration, now: testNow,
                        afterOpen: { handle in try? await kit.close(handle) })
                }
                return nil
            } catch {
                return "\(error)"
            }
        }

        let thrownText = try #require(thrown, "openAndWire must throw when a wiring step fails")
        let lines = stderr.components(separatedBy: "\n")
        let prefix = "mootx01 serve: estate 'alpha' did not close after its open failed: "
        let closeLines = lines.filter { $0.hasPrefix(prefix) }
        #expect(closeLines.count == 1,
                "one stderr line names the estate whose close failed; stderr was: \(stderr)")
        #expect(closeLines.allSatisfy { $0.count > prefix.count },
                "the line carries the close's error; stderr was: \(stderr)")
        #expect(!thrownText.isEmpty, "the open's error is still the one thrown")
    }
}
#endif
