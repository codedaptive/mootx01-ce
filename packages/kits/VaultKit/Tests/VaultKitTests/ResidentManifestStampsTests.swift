import Foundation
import Testing
@testable import VaultKit
import VaultKitTestSupport

@Suite("ResidentManifestStamps")
struct ResidentManifestStampsTests {
    private let date = Date(timeIntervalSince1970: 0)
    private let abcHash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    private let emptyHash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"

    @Test func stampAndRestampReplaceHashAndRow() {
        var stamps = ResidentManifestStamps()
        stamps.stamp(path: "a.md", vaultText: "abc", drawerID: "first")
        #expect(stamps.entries["a.md"] == .init(sha256: abcHash, drawerID: "first"))
        stamps.stamp(path: "a.md", vaultText: "", drawerID: "second")
        #expect(stamps.entries == ["a.md": .init(sha256: emptyHash, drawerID: "second")])
    }

    @Test func emptyCommitWritesNothing() {
        let files = MemoryResidentVaultFiles()
        ResidentManifestStamps().commit(to: files, stampedAt: date)
        #expect(!files.exists(files.vaultURL.appendingPathComponent(VaultExportManifest.relativePath)))
    }

    @Test func commitWritesEntries() throws {
        let files = MemoryResidentVaultFiles()
        var stamps = ResidentManifestStamps()
        stamps.stamp(path: "a.md", vaultText: "abc", drawerID: "row")
        stamps.commit(to: files, stampedAt: date)
        let manifest = try #require(try files.readManifest())
        #expect(manifest.files == ["a.md": .init(sha256: abcHash, drawerID: "row")])
    }

    @Test func preclearPreservesExistingHashAndClearsRow() throws {
        let files = MemoryResidentVaultFiles()
        var stamps = ResidentManifestStamps()
        stamps.stamp(path: "a.md", vaultText: "abc", drawerID: "row")
        stamps.commit(to: files, stampedAt: date)
        ResidentManifestStamps.preclear(["a.md": ""], in: files, stampedAt: date)
        #expect(try files.readManifest()?.files["a.md"] == .init(sha256: abcHash, drawerID: nil))
    }

    @Test func preclearNewPathHashesText() throws {
        let files = MemoryResidentVaultFiles()
        ResidentManifestStamps.preclear(["new.md": "abc"], in: files, stampedAt: date)
        #expect(try files.readManifest()?.files["new.md"] == .init(sha256: abcHash, drawerID: nil))
    }

    @Test func emptyPreclearWritesNothing() {
        let files = MemoryResidentVaultFiles()
        ResidentManifestStamps.preclear([:], in: files, stampedAt: date)
        #expect(!files.exists(files.vaultURL.appendingPathComponent(VaultExportManifest.relativePath)))
    }

    @Test func restartReadWithoutManifestIsNil() {
        #expect(ResidentManifestStamps.readForRestart(from: MemoryResidentVaultFiles()) == nil)
    }

    @Test func restartReadOfInvalidManifestIsNil() {
        let files = MemoryResidentVaultFiles()
        files.write("not json", to: files.vaultURL.appendingPathComponent(VaultExportManifest.relativePath))
        #expect(ResidentManifestStamps.readForRestart(from: files) == nil)
    }

    @Test func restartReadReturnsManifest() {
        let files = MemoryResidentVaultFiles()
        files.write(#"{"version":2,"exportedAt":"old","noteCount":1,"files":{"a.md":{"sha256":"hash","drawerID":"row"}}}"#,
                    to: files.vaultURL.appendingPathComponent(VaultExportManifest.relativePath))
        let manifest = ResidentManifestStamps.readForRestart(from: files)
        #expect(manifest?.version == 2)
        #expect(manifest?.files == ["a.md": .init(sha256: "hash", drawerID: "row")])
    }

    @Test func invalidManifestSurvivesFailedCommit() throws {
        let files = MemoryResidentVaultFiles()
        let url = files.vaultURL.appendingPathComponent(VaultExportManifest.relativePath)
        files.write("not json", to: url)
        var stamps = ResidentManifestStamps()
        stamps.stamp(path: "a.md", vaultText: "abc", drawerID: "row")
        stamps.commit(to: files, stampedAt: date)
        #expect(try files.read(url) == "not json")
    }

    @Test func invalidManifestSurvivesFailedPreclear() throws {
        let files = MemoryResidentVaultFiles()
        let url = files.vaultURL.appendingPathComponent(VaultExportManifest.relativePath)
        files.write("not json", to: url)
        ResidentManifestStamps.preclear(["a.md": "abc"], in: files, stampedAt: date)
        #expect(try files.read(url) == "not json")
    }

    /// The fake's unreadable flag makes `readManifest` throw while its merge still
    /// sees the stored bytes, so the pre-clear's merge result is observable.
    @Test func preclearOfUnreadableManifestHashesTexts() throws {
        let files = MemoryResidentVaultFiles()
        let url = files.vaultURL.appendingPathComponent(VaultExportManifest.relativePath)
        files.write(#"{"version":2,"exportedAt":"old","noteCount":1,"files":{"a.md":{"sha256":"hash","drawerID":"row"}}}"#,
                    to: url)
        files.setUnreadable(true, url)
        ResidentManifestStamps.preclear(["a.md": "abc", "b.md": ""], in: files, stampedAt: date)
        files.setUnreadable(false, url)
        #expect(try files.readManifest()?.files == [
            "a.md": .init(sha256: abcHash, drawerID: nil),
            "b.md": .init(sha256: emptyHash, drawerID: nil),
        ])
    }

    /// An unreadable manifest logs exactly one `.preclearRead` line, naming the
    /// fake's read error (`CocoaError(.fileReadNoPermission)`).
    @Test func preclearOfUnreadableManifestLogsOneLine() {
        let files = MemoryResidentVaultFiles()
        let url = files.vaultURL.appendingPathComponent(VaultExportManifest.relativePath)
        files.write(#"{"version":2,"exportedAt":"old","noteCount":1,"files":{}}"#, to: url)
        files.setUnreadable(true, url)
        var lines: [String] = []
        ResidentManifestStamps.preclear(["a.md": "abc"], in: files, stampedAt: date) { lines.append($0) }
        #expect(lines == [ResidentManifestStamps.logLine(.preclearRead, error: CocoaError(.fileReadNoPermission))])
    }

    @Test func preclearOfReadableManifestLogsNothing() {
        let files = MemoryResidentVaultFiles()
        files.write(#"{"version":2,"exportedAt":"old","noteCount":1,"files":{}}"#,
                    to: files.vaultURL.appendingPathComponent(VaultExportManifest.relativePath))
        var lines: [String] = []
        ResidentManifestStamps.preclear(["a.md": "abc"], in: files, stampedAt: date) { lines.append($0) }
        #expect(lines.isEmpty)
    }

    private struct FixedError: Error, CustomStringConvertible {
        var description: String { "disk gone" }
    }

    @Test func logLineForEachStep() {
        #expect(ResidentManifestStamps.logLine(.preclearRead, error: FixedError())
            == "VaultResidentService: export manifest unreadable; pre-clear keeps the text hashes: disk gone")
        #expect(ResidentManifestStamps.logLine(.restartRead, error: FixedError())
            == "VaultResidentService: export manifest unreadable; restart treats every path as stampless: disk gone")
        #expect(ResidentManifestStamps.logLine(.merge(purpose: "stamp"), error: FixedError())
            == "VaultResidentService: export manifest stamp failed: disk gone")
        #expect(ResidentManifestStamps.logLine(.merge(purpose: "pre-clear"), error: FixedError())
            == "VaultResidentService: export manifest pre-clear failed: disk gone")
    }
}
