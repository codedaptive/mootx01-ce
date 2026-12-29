import Testing
import Foundation
@testable import MootInstallerCore

extension HarnessMemoryRestoreTests {

    @Test(arguments: [
        ("y\n", true, "  Restore 2 memory file(s) to project 'p'? [y/N] "),
        ("n\n", false, "  Restore 2 memory file(s) to project 'p'? [y/N]   Skipped 'p'\n"),
    ] as [(String?, Bool, String)])
    func askRestoreProjectAnswers(input: String?, expected: Bool, expectedWritten: String) {
        var written = ""
        let answer = HarnessMemoryRestore.askRestoreProject(
            slug: "p", fileCount: 2, readLine: { input }, write: { written += $0 }
        )
        #expect(answer == expected)
        #expect(written == expectedWritten)
    }

    @Test func restoreMemoriesAsksOncePerProject() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        var answers = ["n", "y"]
        var written = ""

        let results = await HarnessMemoryRestore.restoreMemories(
            homeDirectory: home, daemon: offerDaemon(),
            readLine: { answers.isEmpty ? nil : answers.removeFirst() },
            write: { written += $0 },
            restoreAll: false, yes: false, noRestore: false
        )

        #expect(written == "  Restore 1 memory file(s) to project 'Zed'? [y/N]   Skipped 'Zed'\n"
            + "  Restore 2 memory file(s) to project 'alpha'? [y/N] ")
        let projects = HarnessMemoryPaths.claudeProjectsURL(homeDirectory: home)
        #expect(!FileManager.default.fileExists(atPath: projects.appendingPathComponent("Zed").path))
        let alphaMemory = projects.appendingPathComponent("alpha/memory")
        #expect(FileManager.default.fileExists(atPath: alphaMemory.appendingPathComponent("a.md").path))
        #expect(FileManager.default.fileExists(atPath: alphaMemory.appendingPathComponent("b.md").path))
        #expect(restoredResults(results ?? []).count == 2)
    }

    @Test func restoreMemoriesRestoreAllReadsNothing() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        var reads = 0
        var written = ""

        let results = await HarnessMemoryRestore.restoreMemories(
            homeDirectory: home, daemon: offerDaemon(),
            readLine: { reads += 1; return "n" },
            write: { written += $0 },
            restoreAll: true, yes: false, noRestore: false
        )

        #expect(reads == 0)
        #expect(written == "")
        #expect(restoredResults(results ?? []).count == 3)
    }

    @Test func restoreMemoriesYesReadsNothing() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        var reads = 0
        var written = ""

        let results = await HarnessMemoryRestore.restoreMemories(
            homeDirectory: home, daemon: offerDaemon(),
            readLine: { reads += 1; return "n" },
            write: { written += $0 },
            restoreAll: false, yes: true, noRestore: false
        )

        #expect(reads == 0)
        #expect(written == "")
        #expect(restoredResults(results ?? []).count == 3)
    }

    @Test func restoreMemoriesNoRestoreMakesNoCall() async throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let daemon = offerDaemon()
        var reads = 0
        var written = ""

        let results = await HarnessMemoryRestore.restoreMemories(
            homeDirectory: home, daemon: daemon,
            readLine: { reads += 1; return "y" },
            write: { written += $0 },
            restoreAll: false, yes: false, noRestore: true
        )

        #expect(results == nil)
        #expect(daemon.listedPrefixes.isEmpty)
        #expect(reads == 0)
        #expect(written == "  Restore skipped (--no-restore).\n")
    }
}
