#if os(macOS)
import ArgumentParser
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

@Suite("Requested posture sites", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct RequestedPostureSitesTests {
    @Test(arguments: [
        ("reindex", "mootx01 reindex: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
        ("facts", "mootx01 facts: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
        ("status", "mootx01 status: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
        ("drain", "mootx01 drain: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
        ("dream", "mootx01 dream: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
        ("serve", "mootx01 serve: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
        ("jev-judge", "mootx01 jev-judge: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
        ("recall-effort", "mootx01 recall-effort: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."),
        ("candidate-pick", "mootx01 candidate-pick: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.")
    ])
    func refusesWithoutWriting(site: String, expected: String) async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let record = try scratch.addEstate("posture", manifest: false)
        _ = try await FormatStampFixture.provisionCurrent(at: record.directory, name: record.name)
        try scratch.activate(record.name)
        try EstateCatalog.writeManifest(
            EstateManifest(name: record.name, schemaVersion: GeniusLocusKitSchema.version,
                           formatVersion: .current, encryption: .encrypted,
                           created: "2026-10-14T00:00:00Z"), to: record)
        let databaseBefore = try Data(contentsOf: record.databaseURL)
        let manifestBefore = try Data(contentsOf: record.manifestURL)
        let stderr = CapturedText()
        await Mootx01Output.$writer.withValue(.init(
            standardOutput: { _ in }, standardError: { stderr.append($0) })) {
            do {
                switch site {
                case "reindex":
                    try await ReindexCommand.parse(["--lane", "keyword", "--db", record.name]).run()
                case "facts":
                    try await FactsFloorCommand.parse(["--db", record.name]).run()
                case "status":
                    try await StatusCommand.parse([]).run()
                case "drain":
                    try await DrainCommand.drain(db: record.name)
                case "dream":
                    try await DreamCommand.parse(["--db", record.name]).run()
                case "serve":
                    try await ServeCommand.parse(["--db", record.name]).run()
                case "jev-judge":
                    try await JevJudgeCommand.parse(["--db", record.name]).run()
                case "recall-effort":
                    try await RecallEffortCommand.parse(["low", "--db", record.name]).run()
                case "candidate-pick":
                    try await CandidatePickCommand.parse(["score", "--db", record.name]).run()
                default:
                    Issue.record("unknown site \(site)")
                }
                Issue.record("\(site) admitted the mismatched posture")
            } catch let code as ExitCode {
                #expect(code == .failure)
            } catch {
                Issue.record("expected ExitCode.failure, got \(error)")
            }
        }
        #expect(stderr.value.split(separator: "\n").filter { $0 == Substring(expected) }.count == 1)
        #expect(try Data(contentsOf: record.databaseURL) == databaseBefore)
        #expect(try Data(contentsOf: record.manifestURL) == manifestBefore)
    }

    @Test func settleRefusesPostureMismatchFromManifestRefresh() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let record = try scratch.addEstate("posture", manifest: false)
        _ = try await FormatStampFixture.provisionCurrent(at: record.directory, name: record.name)
        let stderr = CapturedText()
        await Mootx01Output.$writer.withValue(.init(
            standardOutput: { _ in }, standardError: { stderr.append($0) })) {
            do {
                try await DrainCommand.drain(db: record.name, refreshManifest: { _, _, _, _ in
                    throw EstateOpenPosture.PostureMismatch.encryptedRequestedOnPlaintextFile
                })
                Issue.record("drain admitted a manifest refresh posture mismatch")
            } catch let code as ExitCode {
                #expect(code == .failure)
            } catch {
                Issue.record("expected ExitCode.failure, got \(error)")
            }
        }
        let expected = "mootx01 drain: estate posture refused: the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade."
        #expect(stderr.value.split(separator: "\n").filter { $0 == Substring(expected) }.count == 1)
    }
}
#endif
