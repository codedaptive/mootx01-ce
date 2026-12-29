#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

@Suite("MultiEstateMount: held database skips", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct MultiEstateMountHeldDatabaseTests {
    @Test func aMountWhoseDatabaseIsAHardLinkToTheServedDatabaseIsSkippedBeforeItsOpen() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let duplicate = try scratch.addEstate("dup", manifest: true)
        try FileManager.default.linkItem(at: served.databaseURL, to: duplicate.databaseURL)
        let before = try FormatStampSnapshot(duplicate)
        let line = MountSkipServe.skipLine("dup", reason: "the estate file \(duplicate.databaseURL.path) is already served; an estate is served once", recorded: false, flagged: true)
        let reads = MountHeaderReads()
        let (run, roster) = try await ServeMounts.$databaseHeaderReadProbe.withValue({ reads.record($0) }) {
            try await MountSkipServe.run(
                ["serve", "--http", "\(MountSkipServe.port)", "--db", served.directory.path, "--mount", "dup"], in: scratch)
        }
        #expect(!reads.value.contains { $0.resolvingSymlinksInPath().path == duplicate.databaseURL.resolvingSymlinksInPath().path })
        MountSkipServe.expectCarriedOn(run, roster: roster, skip: line,
                                       paths: ServeMounts.privatePaths(of: duplicate), served: ["served"])
        try MountSkipServe.expectManifestAndWALUntouched(duplicate, before: before)
    }
}
#endif
