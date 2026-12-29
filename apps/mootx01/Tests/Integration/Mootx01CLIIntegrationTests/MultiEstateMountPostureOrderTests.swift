// MultiEstateMountPostureOrderTests.swift
// Proves that `serve` resolves a later mount's posture before the first mount opens. A failed
// posture prints a skip line, the one posture output this test reads, so `broken`, the second
// mount in set order, has a posture that fails: its skip line must come on stderr before the
// header-read probe's marker for `good`, the first mount opened. The other serve ordering
// tests are in MultiEstateMountServeTests.swift and its + files.

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import Mootx01TestSupport
@testable import mootx01

@Suite("MultiEstateMount: posture before open", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct MultiEstateMountPostureOrderTests {
    @Test("a later mount's posture is resolved before the first mount opens")
    func aLaterMountsPostureIsResolvedBeforeTheFirstMountOpens() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let goodRecord = try scratch.addEstate("good", manifest: true)
        let good = try await FormatStampFixture.provisionCurrent(at: goodRecord.directory, name: "good")
        let broken = try scratch.addEstate("broken", manifest: false)
        try Data("not json".utf8).write(to: broken.manifestURL)
        let postureError = try FormatStampFixture.thrownError {
            _ = try ServeCommand.resolveAtRestPosture(for: broken)
        }
        let skip = MountSkipServe.skipLine(
            "broken", reason: "estate encryption posture unavailable: \(postureError)",
            recorded: false, flagged: true)
        let marker = "posture-order probe: open \(good.databaseURL.resolvingSymlinksInPath().path)"

        let (run, roster) = try await ServeMounts.$databaseHeaderReadProbe.withValue({ url in
            let line = "posture-order probe: open \(url.resolvingSymlinksInPath().path)\n"
            Mootx01Output.writer?.standardError(line)
        }) {
            try await MountSkipServe.run(
                ["serve", "--http", "\(MountSkipServe.port)", "--db", served.directory.path,
                 "--mount", "good", "--mount", "broken"], in: scratch)
        }

        let lines = run.stderr.components(separatedBy: "\n")
        let skipIndex = try #require(lines.firstIndex(of: skip), "broken's posture skip must be reported")
        let markerIndex = try #require(lines.firstIndex(of: marker), "good's open must read its header")
        #expect(skipIndex < markerIndex, "broken's posture skip precedes good's open; stderr was: \(run.stderr)")
        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: skip, paths: ServeMounts.privatePaths(of: broken), served: ["served", "good"])
    }
}
#endif
