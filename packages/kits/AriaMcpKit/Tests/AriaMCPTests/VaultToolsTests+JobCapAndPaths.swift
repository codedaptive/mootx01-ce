// VaultToolsTests+JobCapAndPaths.swift: the vault job cap (atomic, freed on completion and on a throwing preflight, concurrent) and path containment.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import VaultKit
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

extension VaultToolsTests {

    // MARK: - Vault job cap atomicity (TOCTOU)

    /// `checkAndRegister` enforces the cap in a single actor turn: after K
    /// successful registrations the (K+1)th call must throw without registering.
    @Test func vaultJobCapIsEnforcedAtomically() async throws {
        let registry = VaultJobRegistry()
        let maxJobs = 2

        // Register up to the cap — both should succeed.
        let id1 = try await registry.checkAndRegister(
            kind: .`import`, vaultPath: "/tmp/a", maxJobs: maxJobs)
        let id2 = try await registry.checkAndRegister(
            kind: .`export`, vaultPath: "/tmp/b", maxJobs: maxJobs)
        #expect(!id1.isEmpty)
        #expect(!id2.isEmpty)
        #expect(id1 != id2)

        // Third call must throw — cap is reached.
        await #expect(throws: JSONRPCError.self) {
            _ = try await registry.checkAndRegister(
                kind: .`import`, vaultPath: "/tmp/c", maxJobs: maxJobs)
        }
    }

    /// After a running job completes, the cap slot is freed and a new
    /// `checkAndRegister` succeeds.
    @Test func vaultJobCapFreesSlotOnCompletion() async throws {
        let registry = VaultJobRegistry()
        let maxJobs = 1

        // Fill the cap.
        let id1 = try await registry.checkAndRegister(
            kind: .`import`, vaultPath: "/tmp/x", maxJobs: maxJobs)
        // Cap is full — second call must throw.
        await #expect(throws: JSONRPCError.self) {
            _ = try await registry.checkAndRegister(
                kind: .`import`, vaultPath: "/tmp/y", maxJobs: maxJobs)
        }

        // Complete the running job — slot is freed.
        await registry.complete(
            jobID: id1,
            result: .imported(ImportResult(
                drawersWritten: 0, drawersUpdated: 0, itemsSkipped: 0,
                tunnelsCreated: 0, fdcClassified: 0, fdcUnclassified: 0,
                drawersSkippedUnchanged: 0, drawersSkippedTombstoned: 0)))

        // Now a new registration must succeed.
        let id2 = try await registry.checkAndRegister(
            kind: .`export`, vaultPath: "/tmp/z", maxJobs: maxJobs)
        #expect(!id2.isEmpty)
    }

    // MARK: - Cap-before-preflight and slot-release-on-throw

    /// The vault import cap is enforced BEFORE the expensive preflight runs.
    /// `checkAndRegister` is the FIRST operation in the selected-v2 import launch —
    /// a full cap rejects the (N+1)th call immediately, before `hashAllNotes`
    /// enumerates any files.
    ///
    /// Verified at the registry level: pre-fill N slots, then attempt a
    /// registration. The cap error is thrown by `checkAndRegister` itself, so no
    /// filesystem work is performed. Release one slot; the next registration must
    /// succeed, confirming the slot count is exactly at the cap (no undercount, no
    /// overflow).
    @Test func import_cap_enforced_before_expensive_preflight() async throws {
        let registry = VaultJobRegistry()
        let maxJobs = 4

        // Fill the cap to its limit.
        var heldIDs: [String] = []
        for i in 0..<maxJobs {
            let id = try await registry.checkAndRegister(
                kind: .`import`, vaultPath: "/tmp/held-\(i)", maxJobs: maxJobs)
            heldIDs.append(id)
        }

        // The (N+1)th call must throw the cap error — `checkAndRegister` is the
        // first operation, so no hashAllNotes has run yet.
        await #expect(throws: JSONRPCError.self) {
            _ = try await registry.checkAndRegister(
                kind: .`import`, vaultPath: "/tmp/overflow", maxJobs: maxJobs)
        }

        // Release one slot and confirm a new registration succeeds — the
        // running count was exactly maxJobs (no over-count, no undercount).
        await registry.complete(
            jobID: heldIDs[0],
            result: .imported(ImportResult(
                drawersWritten: 0, drawersUpdated: 0, itemsSkipped: 0,
                tunnelsCreated: 0, fdcClassified: 0, fdcUnclassified: 0,
                drawersSkippedUnchanged: 0, drawersSkippedTombstoned: 0)))
        let newID = try await registry.checkAndRegister(
            kind: .`import`, vaultPath: "/tmp/after-release", maxJobs: maxJobs)
        #expect(!newID.isEmpty, "After releasing one slot, a new registration must succeed")
    }

    /// When `hashAllNotes` throws after the slot is acquired, the pre-Task
    /// catch in the selected-v2 import launch releases the slot via `fail()` so the throwing
    /// preflight never permanently consumes cap capacity. A subsequent valid
    /// import must succeed.
    ///
    /// A regular `.md` file with no read permissions triggers the throw —
    /// `hashAllNotes` successfully detects the file is regular (via the
    /// cached `.isRegularFileKey` resource value, readable from directory
    /// entry metadata) and then fails at `Data(contentsOf:)`.
    @Test func import_throwing_preflight_releases_slot() async throws {
        let vault = makeVaultScratchDir(in: ScratchDirectory.active)
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: vault) }

        // A regular .md file with mode 0o000 — readable metadata (stat),
        // but Data(contentsOf:) throws EPERM. This triggers hashAllNotes to
        // throw after checkAndRegister has already acquired the slot.
        let unreadable = vault.appendingPathComponent("unreadable.md")
        try "# Permission denied".write(to: unreadable, atomically: true, encoding: .utf8)
        try FileManager.default.setAttributes(
            [.posixPermissions: NSNumber(value: 0o000)],
            ofItemAtPath: unreadable.path)
        defer {
            // Restore read permissions so the temp dir can be cleaned up.
            try? FileManager.default.setAttributes(
                [.posixPermissions: NSNumber(value: 0o644)],
                ofItemAtPath: unreadable.path)
        }

        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "v2-throw-preflight"))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // The import must fail: hashAllNotes cannot read the file, the error
        // propagates after the slot-release guard runs fail(), and — because
        // it is a plain Swift error rather than AriaV2DataMobilityLower.Failure —
        // AriaV2DataMobility.execute's generic catch surfaces it as isError:true
        // with the same "mobility_unavailable" refusal an unknown job_id gets
        // (see vault_job_unknown_id_returns_error).
        let failed = try await dispatcher.dispatch(
            name: "moot_vault_import",
            arguments: vaultArgs(["vaultPath": vault.path]))
        let failedObj = try #require(failed.objectValue)
        #expect(failedObj["isError"] == .bool(true), "unreadable preflight must surface as isError:true")
        let error = try #require(failedObj["structuredContent"]?.objectValue?["error"]?.objectValue)
        #expect(error["code"] == .string("mobility_unavailable"))

        // After the throwing preflight, the slot must be released. A subsequent
        // valid import must succeed — cap not permanently exhausted.
        let validVault = makeVaultScratchDir(in: ScratchDirectory.active)
        try FileManager.default.createDirectory(at: validVault, withIntermediateDirectories: true)
        try "# Valid note\n\nContent.".write(
            to: validVault.appendingPathComponent("valid.md"),
            atomically: true, encoding: .utf8)
        defer { try? FileManager.default.removeItem(at: validVault) }

        let result = try await dispatcher.dispatch(
            name: "moot_vault_import",
            arguments: vaultArgs(["vaultPath": validVault.path]))
        let resultObj = try #require(result.objectValue)
        #expect(resultObj["isError"] == .bool(false),
                "Valid import must succeed after slot was released by throwing preflight")
        let data = try #require(resultObj["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(data["job_id"]?.stringValue != nil)
    }

    /// Concurrent `checkAndRegister` calls with maxJobs=K: exactly K succeed
    /// and the remainder are rejected. Because `VaultJobRegistry` is an actor,
    /// all calls are serialized — no two can observe the same running count
    /// between check and insert.
    @Test func vaultJobCapNeverExceededUnderConcurrentLaunches() async throws {
        let registry = VaultJobRegistry()
        let maxJobs = 3
        let total = 10

        // Fire total concurrent checkAndRegister calls in a TaskGroup.
        let results: [Result<String, any Error>] = await withTaskGroup(
            of: Result<String, any Error>.self
        ) { group in
            for i in 0..<total {
                group.addTask {
                    do {
                        let id = try await registry.checkAndRegister(
                            kind: .`import`, vaultPath: "/tmp/concurrent-\(i)", maxJobs: maxJobs)
                        return .success(id)
                    } catch {
                        return .failure(error)
                    }
                }
            }
            var collected: [Result<String, any Error>] = []
            for await r in group { collected.append(r) }
            return collected
        }

        let successes = results.filter { if case .success = $0 { return true }; return false }
        let failures  = results.filter { if case .failure = $0 { return true }; return false }
        #expect(successes.count == maxJobs,
                "Expected exactly \(maxJobs) successful registrations; got \(successes.count)")
        #expect(failures.count == total - maxJobs,
                "Expected \(total - maxJobs) rejections; got \(failures.count)")
    }

    // MARK: - Path containment

    @Test func pathIsWithinComparesWholeComponents() {
        let vectors = [
            (root: "/x/vault", candidate: "/x/vault", expected: true),
            (root: "/x/vault", candidate: "/x/vault/.moot", expected: true),
            (root: "/x/vault", candidate: "/x/vault-evil/.moot", expected: false),
            (root: "/x/vault", candidate: "/x", expected: false),
            (root: "/", candidate: "/x/vault", expected: true),
        ]
        for vector in vectors {
            #expect(VaultTools.pathIsWithin(
                URL(fileURLWithPath: vector.candidate),
                root: URL(fileURLWithPath: vector.root)) == vector.expected,
                "root \(vector.root), candidate \(vector.candidate)")
        }
    }
}
