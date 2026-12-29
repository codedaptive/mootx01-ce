// UpgradeForwardingRouteTests+ReExec.swift
//
// UpgradeForwardingRouteTests: the re-exec routes (the unlaunchable fallback, a launched
// child that converges, and one that fails).

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests.UpgradeForwardingRouteTests {
    /// The re-exec fallback converges in this image when the freshly placed binary cannot be
    /// launched, the only case that permits convergence in the parent image. The source is a
    /// scratch stub whose `#!` names an interpreter that does not exist, so placement copies
    /// it to the scratch home, the real re-exec fails to launch it (`.unlaunchable`), and the
    /// fallback runs `runConvergence` here. What changes: the `provideKey:` at the fallback
    /// call site and the one inside `runConvergence`. What proves it: the route returns
    /// normally, prints the in-image note, the install steps ran in this process, stub
    /// count == 1 and the manifest still encrypted; the real home's install files are
    /// unchanged. It fails with `provideKey: nil` at either site. The `--converge-only`
    /// arguments of a launched child are pinned by `reExecRunsPlacedBinaryWithConvergeOnly`.
    ///
    /// This is the one route that moves real files, which is why it asserts where: the
    /// placed binary is under the scratch home and the real home's footprint is identical
    /// before and after. The `--from` path is a local build, so no release download or
    /// Gatekeeper quarantine is reached. `updatePluginManifestIfNeeded` lists the Codex
    /// plugins through the bound `CodexRunnerStub`: the gate asserts it recorded exactly one
    /// call, `plugin list --json` on the scratch home, which also shows no `codex` process
    /// started (the production runner is taken only when the seam is unbound). The stub's
    /// empty listing ends the refresh there; the bundle census gate finds no daemon bundle
    /// under the scratch home, and the encryption offer returns on an absent file.
    @Test func reExecFallbackForwardsKeyCustody() async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        let source = try Self.writeStubBinary(scratch, script: "#!/nonexistent/mootx01-interpreter\nexit 0\n")
        let realHome = FileManager.default.homeDirectoryForCurrentUser
        try #require(realHome.standardizedFileURL != scratch.home.standardizedFileURL)
        let realBefore = Self.installFootprint(home: realHome)
        let provider = Provider()
        let recorder = StepsRecorder()
        let codex = CodexRunnerStub()
        let outcome = try await Self.runCapturingStdout {
            try await Self.run(["--from", source.path, "--db", "absent", "--yes"],
                               scratch: scratch, provider: provider, recorder: recorder, codex: codex)
        }
        #expect(outcome.thrown == nil, "an unlaunchable child falls back and converges; threw \(String(describing: outcome.thrown))")
        // The Rust port's one note (`after_reexec`), printed once, before the fallback runs.
        let note = "Note: converging with the previous binary — the installed one could not run ("
        #expect(outcome.stdout.components(separatedBy: note).count == 2,
                "the fallback must print the one in-image note exactly once; stdout: \(outcome.stdout)")
        #expect(outcome.stdout.components(separatedBy: "Note:").count == 2,
                "no other note accompanies the fallback; stdout: \(outcome.stdout)")
        try #require(codex.calls.count == 1,
                     "the re-exec fallback must list Codex plugins once, through the stub runner")
        #expect(codex.calls.first?.arguments == ["plugin", "list", "--json"])
        #expect(codex.calls.first?.home.standardizedFileURL == scratch.home.standardizedFileURL,
                "the Codex listing must be made for the scratch home")
        let placed = MootPaths.installedBinaryURL(homeDirectory: scratch.home)
        #expect(FileManager.default.isExecutableFile(atPath: placed.path), "placement must land under the scratch home")
        #expect(Self.installFootprint(home: realHome) == realBefore, "the real home's install files must be untouched")
        try Self.expectCustodyForwarded(scratch, provider, recorder)
    }

    /// The normal route: the placed binary launches, is re-executed with `--converge-only`,
    /// and exits 0, so the child converged and this image does not converge again. The stub
    /// records its arguments. What proves it: the recorded arguments, a normal return, no key
    /// requested and no install step run in this process.
    @Test func reExecRunsPlacedBinaryWithConvergeOnly() async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        let childLog = scratch.root.appendingPathComponent("child-args.txt")
        let source = try Self.writeStubBinary(scratch, script: "#!/bin/sh\necho \"$@\" > '\(childLog.path)'\nexit 0\n")
        let realHome = FileManager.default.homeDirectoryForCurrentUser
        let realBefore = Self.installFootprint(home: realHome)
        let provider = Provider()
        let recorder = StepsRecorder()
        let codex = CodexRunnerStub()
        let outcome = try await Self.runCapturingStdout {
            try await Self.run(["--from", source.path, "--db", "absent", "--yes"],
                               scratch: scratch, provider: provider, recorder: recorder, codex: codex)
        }
        #expect(outcome.thrown == nil, "a child that converged ends the upgrade normally; threw \(String(describing: outcome.thrown))")
        #expect(try String(contentsOf: childLog, encoding: .utf8).trimmingCharacters(in: .whitespacesAndNewlines)
                == "upgrade --converge-only --yes --db absent",
                "the placed binary must have been re-executed with --converge-only")
        #expect(provider.calls.isEmpty, "the parent must not converge after the child did")
        #expect(recorder.steps.isEmpty, "the install routine runs in the child, not in this image")
        #expect(Self.installFootprint(home: realHome) == realBefore, "the real home's install files must be untouched")
    }

    /// A launched child that exits non-zero is a child-convergence failure, never retried in
    /// this image: a failure must not become success in another wrapper, and only an
    /// unlaunchable child falls back. The stub records its arguments and exits 1. What proves
    /// it: the typed `.childConvergence` failure carrying `.childFailed(.code(1))`, no key requested
    /// (the in-image `runConvergence` would ask once), no install step run here, and the
    /// manifest still encrypted.
    @Test func reExecChildFailureFailsWithoutInImageConvergence() async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        let childLog = scratch.root.appendingPathComponent("child-args.txt")
        let source = try Self.writeStubBinary(scratch, script: "#!/bin/sh\necho \"$@\" > '\(childLog.path)'\nexit 1\n")
        let provider = Provider()
        let recorder = StepsRecorder()
        let codex = CodexRunnerStub()
        let outcome = try await Self.runCapturingStdout {
            try await Self.run(["--from", source.path, "--db", "absent", "--yes"],
                               scratch: scratch, provider: provider, recorder: recorder, codex: codex)
        }
        var childFailed = false
        if case .estateStep(.childConvergence, .refused(.childFailed(.code(1))))? = outcome.thrown { childFailed = true }
        #expect(childFailed, "a child exiting 1 must fail the child-convergence step; threw \(String(describing: outcome.thrown))")
        #expect(FileManager.default.fileExists(atPath: childLog.path), "the placed binary must have been launched")
        #expect(!outcome.stdout.contains("Note:"), "a launched child is never retried here")
        #expect(provider.calls.isEmpty, "runConvergence must not run in this image after the child failed")
        #expect(recorder.steps.isEmpty, "no install step runs in this image after the child failed")
        #expect(try EstateCatalog.readManifest(of: scratch.record).encryption == .encrypted)
    }
}
#endif
