#if os(macOS) && canImport(CoreAI)
import Darwin
@testable import FactExtractionKitProviders
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import ModelRuntimeKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport
@testable import mootx01

/// Entry-path characterizations of the resident and dreaming builders' child installs.
@Suite("mootai child entry installs")
struct MootAIChildEntryInstallTests {
    /// The clock passed to the estate preparation and dreaming batch.
    private static let now = Date(timeIntervalSince1970: 1_790_000_000)

    /// An isolated install and the hosted classifier used to probe its child.
    private typealias Layout = (root: URL, binary: URL, mootai: URL, fdc: ModelPackageDescriptor)

    /// A sibling stub that records its executable, first argument and PID before exiting.
    private static func layout() throws -> Layout {
        let install = try MootAIChildConfigurationTests.layout()
        do {
            try "#!/bin/sh\nprintf '%s\\t%s\\t%s\\n' \"$0\" \"$1\" \"$$\" >> \"$0.launches\"\nexit 0\n"
                .write(to: install.mootai, atomically: true, encoding: .utf8)
            try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: install.mootai.path)
            let models = install.root.appendingPathComponent("models")
            try FileManager.default.createDirectory(at: models, withIntermediateDirectories: true)
            let (fdc, _, _) = try otherCoreAIDescriptors(in: models)
            try MootAIChildConfigurationTests.addToConfig(install.root, [
                "fact_extraction": ["classifier_coreai_asset": models.appendingPathComponent("gliclass-edge-fp32.aimodel").path,
                                    "classifier_tokenizer": models.appendingPathComponent("tokenizer.json").path,
                                    "classifier_version": "v1"],
                "fdc_scoring": ["enabled": true, "profile_id": "p", "policy_revision": "r", "minimum_score": 0.5,
                                "quality_rank": 1]])
            return (install.root, install.binary, install.mootai, fdc)
        } catch {
            try? FileManager.default.removeItem(at: install.root)
            throw error
        }
    }

    /// Creates the estate with the same current layout as the product's first open, on the
    /// token minted for `storage`'s database before anything opened it, and closes the estate on
    /// either outcome.
    private static func withEstate(storage: any Storage, newDatabase: NewEstateDatabase,
                                   _ body: (GeniusLocusKit, EstateHandle) async throws -> Void) async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "entry-install-test")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        do {
            _ = try await GLKMigrationCatalog.createCurrentLayout(
                kit: kit, handle: handle, newDatabase: newDatabase, now: now)
            try await body(kit, handle)
        } catch {
            try? await kit.close(handle)
            throw error
        }
        try await kit.close(handle)
    }

    /// Swift twin of Rust `host_launch_installs_the_sibling_child_through_its_builders` (R-14).
    // slow: end-to-end product validation (live estate, FDC build)
    @Test("the resident entry activates its lattice scorer and installs the sibling child through its builders")
    func hostLaunchInstallsTheSiblingChildThroughItsBuilders() async throws {
        let layout = try Self.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let slot = ProcessModelRuntime.MootAIChildSlot()
        #expect(slot.child == nil)
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        guard case let .new(newDatabase) = try await EstateDatabaseClassifier.classify(storage: storage) else {
            Issue.record("a storage nothing has opened must classify as new")
            return
        }
        try await Self.withEstate(storage: storage, newDatabase: newDatabase) { kit, handle in
            let request = LatticeApplyRequest(resultID: "absent-result", sourceID: "absent-source",
                                               expectedSourceRevisionDigest: "absent-revision")
            let before = try await kit.applyActiveLatticeScores(handle, requests: [request],
                                                                actorID: "install-test", now: Self.now)
            #expect(before.first?.disposition == .refused)
            try await ServeCommand.activateResidentScorers(kit: kit, handle: handle,
                settingsDirectory: layout.root, executableURL: layout.binary, posture: .live, mootai: slot)
            let after = try await kit.applyActiveLatticeScores(handle, requests: [request],
                                                               actorID: "install-test", now: Self.now)
            #expect(after.first?.disposition == .stale, "the resident entry activated no lattice scorer")
            try await Self.assertInstalledSiblingChild(slot, layout: layout)
        }
    }

    /// Swift twin of Rust `dreaming_cycle_installs_the_sibling_child_through_its_builders` (R-14).
    // slow: end-to-end product validation (live estate, FDC build)
    @Test("the dreaming entry installs the sibling child through its batch builders")
    func dreamingCycleInstallsTheSiblingChildThroughItsBuilders() async throws {
        let layout = try Self.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let slot = ProcessModelRuntime.MootAIChildSlot()
        #expect(slot.child == nil)
        let databaseURL = layout.root.appendingPathComponent("estate.sqlite")
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: databaseURL),
                                       "an absent database file mints a new-database token")
        let storage = try SQLiteStorage(configuration: .init(estateID: UUID(),
            backend: .sqlite(url: databaseURL, busyTimeout: 5.0)))
        try await Self.withEstate(storage: storage, newDatabase: newDatabase) { kit, handle in
            try await DreamCommand.payModelBatches(kit: kit, handle: handle,
                settingsDirectory: layout.root, executableURL: layout.binary, now: Self.now, mootai: slot)
            try await Self.assertInstalledSiblingChild(slot, layout: layout)
        }
    }

    /// Mirrors Rust's `assert_installed_sibling_child`: load, launch identity, reaping and stop.
    private static func assertInstalledSiblingChild(_ slot: ProcessModelRuntime.MootAIChildSlot,
                                                    layout: Layout) async throws {
        let child = try #require(slot.child, "the entry builders installed no mootai child in the supplied slot")
        #expect(child.executableURL.path == layout.mootai.path)
        await #expect(throws: (any Error).self) {
            _ = try await productFactory(slot).load(descriptor: layout.fdc)
        }
        #expect(await child.childLaunches() >= 1)
        let launches = try String(contentsOf: URL(fileURLWithPath: layout.mootai.path + ".launches"), encoding: .utf8)
        #expect(!launches.isEmpty)
        for launch in launches.split(separator: "\n") {
            let fields = launch.split(separator: "\t", omittingEmptySubsequences: false)
            try #require(fields.count == 3, "invalid launch record: \(launch)")
            #expect(String(fields[0]) == layout.mootai.path)
            #expect(fields[1] == "serve")
            let pid = try #require(Int32(fields[2]))
            try #require(pid > 0 && pid != ProcessInfo.processInfo.processIdentifier)
            // MootAIChild owns this pid's wait handle and exposes no reap event;
            // Foundation reaps it on its own handler, which runs late under load
            // (a zombie still answers kill 0). So wait until the pid is gone, as the
            // Rust twin does; the 600 s bound (Rust HANG_BACKSTOP) only guards a hang.
            let deadline = ContinuousClock.now.advanced(by: .seconds(600))
            while Darwin.kill(pid, 0) == 0 && ContinuousClock.now < deadline {
                try await Task.sleep(for: .milliseconds(10))
            }
            #expect(Darwin.kill(pid, 0) == -1 && errno == ESRCH, "fixture process \(pid) was not reaped")
        }
        _ = await child.stopIfUnused()
        #expect(await child.health() == nil)
    }
}
#endif
