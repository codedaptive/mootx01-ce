// Every route of the real `upgrade` entry that refreshes the estate manifest must hand the
// registered-estate key custody to that refresh. Each test drives the REAL parameterless
// `command.run()` with `UpgradeCommand.keyProvider` bound to a counting stub, on an absent
// registered SQLite estate with an encrypted manifest and no db.key, and asserts the stub
// was called exactly once and the manifest is still encrypted. A route that passes nil
// instead of its provider reaches the manifest write without asking for a key, so the stub
// count stays 0 and the route's test fails.
//
// The same two in-image routes also carry the declaration repair's fail-closed gate (S-212):
// with a v1.18 plaintext declaration over an absent file in a read-only estate directory, the
// real removal fails and each route must exit non-zero with estate.json unchanged and no key
// requested. The `--backfill-only` route's twin is in UpgradeAbsentEstateTests.
//
// Isolation (S-161 / R288): `homeDirectoryOverride`, `installStepsFactory`,
// `releaseDownloaderOverride` and `codexPluginRunnerOverride` bind scratch home, install
// steps, release client and Codex CLI runner; launchctl is stubbed and the key provider
// avoids Keychain. The re-exec fallback reaches `updatePluginManifestIfNeeded` →
// `InstallConvergence.refreshInstalledCodexPlugin`, which takes the bound `CodexRunnerStub`,
// so no `codex` process starts on any route. Nesting serializes the process-wide catalog
// redirect with all other CLI fixtures.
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

extension DrainClosesEstateTests {
@Suite("upgrade forwarding routes", .serialized)
struct UpgradeForwardingRouteTests {
    /// `--converge-only` (the re-executed pass) forwards custody into `runConvergence`.
    /// What changes: the `provideKey:` at the converge-only call site and the one inside
    /// `runConvergence`. What proves it: stub count == 1 and the manifest still encrypted.
    /// It fails with `provideKey: nil` at either site.
    @Test func convergeOnlyForwardsKeyCustody() async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        let provider = Provider()
        let recorder = StepsRecorder()
        let codex = CodexRunnerStub()
        try await Self.run(["--converge-only", "--db", "absent"], scratch: scratch, provider: provider,
                           recorder: recorder, codex: codex)
        try Self.expectCustodyForwarded(scratch, provider, recorder)
    }

    /// The already-up-to-date path refreshes the manifest inside its own estate sequence.
    /// What changes: the `provideKey:` the up-to-date phase passes to `performEstateStep`.
    /// What proves it: the stub feed names the running version, so `latestTag()` is nil and
    /// the run takes that path (one feed request, no download); stub count == 1 and the
    /// manifest still encrypted. It fails with `provideKey: nil` at that site.
    @Test func alreadyUpToDateForwardsKeyCustody() async throws {
        try #require(ProcessInfo.processInfo.environment["MOOTX01_VERSION"] == nil,
                     "MOOTX01_VERSION pins a release and sends the run down the download path")
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        let provider = Provider()
        let recorder = StepsRecorder()
        let codex = CodexRunnerStub()
        let feed = FeedStub()
        try await Self.run(["--db", "absent"], scratch: scratch, provider: provider, recorder: recorder,
                           codex: codex, downloader: feed.downloader(tag: Mootx01.currentVersion))
        #expect(feed.urls.count == 1 && feed.urls.first?.path.hasSuffix("/releases/latest") == true,
                "the run must ask the feed for the newest tag once and download nothing")
        try Self.expectCustodyForwarded(scratch, provider, recorder)
    }

    /// Gate (d), convergence route: the route plain `mootx01 upgrade` takes once the new binary
    /// is placed (`--converge-only`, `runConvergence`). The repair condition holds (a v1.18
    /// plaintext declaration, no database file, no marker) and the estate directory is read-only,
    /// so the real removal fails. The refresh-manifest step throws, `runInstallEstatePhase`
    /// returns a false hook and rethrows the typed failure, so the route must fail closed (see
    /// `expectDeclarationRepairFailedClosed`).
    @Test func convergeOnlyFailedDeclarationRemovalFailsClosed() async throws {
        let scratch = try Scratch(posture: .plaintext, format: .v1_18)
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        let before = try Self.lockEstateDirectory(scratch)
        let provider = Provider()
        let recorder = StepsRecorder()
        let codex = CodexRunnerStub()
        let outcome = try await Self.runCapturingStdout {
            try await Self.run(["--converge-only", "--db", "absent"], scratch: scratch, provider: provider,
                               recorder: recorder, codex: codex)
        }
        try Self.expectDeclarationRepairFailedClosed(outcome, scratch, provider, recorder, manifestBefore: before)
    }

    /// Gate (d), already-up-to-date route: the stub feed names the running version, so the run
    /// converges in this image through its own estate sequence. Same fixture as the convergence
    /// route; the refresh-manifest step throws there too, so the route must fail closed (see
    /// `expectDeclarationRepairFailedClosed`).
    @Test func alreadyUpToDateFailedDeclarationRemovalFailsClosed() async throws {
        try #require(ProcessInfo.processInfo.environment["MOOTX01_VERSION"] == nil,
                     "MOOTX01_VERSION pins a release and sends the run down the download path")
        let scratch = try Scratch(posture: .plaintext, format: .v1_18)
        defer { scratch.tearDown() }
        try requireNoModelsManifest()
        let before = try Self.lockEstateDirectory(scratch)
        let provider = Provider()
        let recorder = StepsRecorder()
        let codex = CodexRunnerStub()
        let feed = FeedStub()
        let outcome = try await Self.runCapturingStdout {
            try await Self.run(["--db", "absent"], scratch: scratch, provider: provider, recorder: recorder,
                               codex: codex, downloader: feed.downloader(tag: Mootx01.currentVersion))
        }
        #expect(feed.urls.count == 1, "the run must ask the feed for the newest tag once and download nothing")
        try Self.expectDeclarationRepairFailedClosed(outcome, scratch, provider, recorder, manifestBefore: before)
    }
}
}
#endif
