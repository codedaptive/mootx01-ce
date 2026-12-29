// ServeInMemoryPostureTests.swift — source-shape guard for the `--in-memory`
// posture rule (R8) and the at-rest posture ordering.
//
// One rule across `aria-mcp` (both ports) and `mootx01 serve` (both ports):
// `--in-memory` opens the catalog, resolves its record, and then serves that
// estate as a TRANSIENT one — federation off, charters off. Swift's decision lives in
// one binding inside `ServeCommand.run`, which the executable target keeps
// out of reach of a test target, so it is checked on the source text — the
// same technique `ServeFrozenGateTests` uses for the frozen gate.
//
// The at-rest posture block must not run on the --in-memory path: otherwise
// `mootx01 serve --in-memory` against an encrypted registered estate would block
// on a Keychain prompt even though no on-disk key is needed.
//
// The manifest refresh is guarded so an in-memory
// serve writes nothing into the estate directory. `encryption` is declared
// as an optional; the in-memory arm sets it to nil and the manifest refresh is
// wrapped in `if let encryption` so it only runs for an on-disk serve.

import Testing
import Foundation

@Suite("ServeCommand in-memory posture (source shape)")
struct ServeInMemoryPostureTests {

    private func serveCommandSource() throws -> String {
        let here = URL(fileURLWithPath: #filePath)
        let source = here
            .deletingLastPathComponent()   // strip the file name
            .deletingLastPathComponent()   // MootInstallerCoreTests
            .deletingLastPathComponent()   // Tests
            .appendingPathComponent("Sources/mootx01/Commands/ServeCommand.swift")
        return try String(contentsOf: source, encoding: .utf8)
    }

    @Test func inMemoryIsServedAsATransientEstate() throws {
        let source = try serveCommandSource()
        #expect(
            source.contains("let registered = estate.kind == .registered && !inMemory"),
            "--in-memory must force the transient posture: without the !inMemory term an in-memory serve of a registered record federates and seeds charters")
    }

    @Test func chartersSeedOnlyForARegisteredOpen() throws {
        let source = try serveCommandSource()
        #expect(source.contains("if registered && posture != .frozen {"),
                "seedDefaultWings must stay under the registered gate")
        #expect(source.contains("try await kit.seedDefaultWings(for: handle, now: now)"))
    }

    @Test func federationAndTheIdentityStoreFollowTheSameBinding() throws {
        let source = try serveCommandSource()
        #expect(source.contains("registered ? nil : InMemoryEstateIdentityKeyStore()"),
                "a non-registered open keeps its Ed25519 identity in memory")
        #expect(source.contains("identityKeyStore: identityKeyStore, federate: registered, frozen: posture == .frozen, now: now)"),
                "federation is the same binding as the identity store and the charters")
    }

    @Test func theRecordIsResolvedBeforeTheBackendIsChosen() throws {
        let source = try serveCommandSource()
        guard let recordIndex = source.range(of: "let registered = estate.kind == .registered"),
              let backendIndex = source.range(of: "let storage: any Storage") else {
            Issue.record("ServeCommand no longer carries the record binding or the storage branch")
            return
        }
        #expect(recordIndex.lowerBound < backendIndex.lowerBound,
                "the catalog record must resolve before the backend is chosen, so a bad --db is refused even under --in-memory")
    }

    // The in-memory branch is entered before EstateOpenPosture.resolveWithKeyOrigin
    // is reached. No posture resolution, no Keychain contact for --in-memory.
    @Test func atRestPostureSkippedForInMemoryServe() throws {
        let source = try serveCommandSource()
        // The retired call must be gone, or a leftover old call would still pass the
        // position checks below.
        #expect(!source.contains("EstateOpenPosture.resolve(for:"),
                "ServeCommand must not keep the retired EstateOpenPosture.resolve(for:) call")
        // The storage declaration marks the start of the branching block.
        // The else clause carries the on-disk path with the posture call.
        guard let storageBranch = source.range(of: "let storage: any Storage"),
              let inMemoryArm = source.range(of: "if inMemory {"),
              let elseArm = source.range(of: "} else {\n            // At-rest posture"),
              let postureCall = source.range(of: "EstateOpenPosture.resolveWithKeyOrigin(for: estate)") else {
            Issue.record("ServeCommand no longer carries the storage branch, the in-memory arm, the on-disk else arm, or the posture call")
            return
        }
        #expect(storageBranch.lowerBound < inMemoryArm.lowerBound,
                "the storage branch must open before the in-memory arm")
        #expect(inMemoryArm.lowerBound < elseArm.lowerBound,
                "the in-memory arm must come before the on-disk else arm")
        #expect(postureCall.lowerBound > elseArm.lowerBound,
                "EstateOpenPosture.resolveWithKeyOrigin must appear only inside the on-disk (else) arm, never before it")
    }

    // encryption is an optional; the in-memory arm sets it
    // to nil; the manifest refresh is guarded by `if let encryption` so an
    // in-memory serve writes nothing into the estate directory.
    @Test func inMemoryServeWritesNoManifest() throws {
        let source = try serveCommandSource()
        #expect(
            source.contains("let encryption: EstateEncryptionConfig?"),
            "encryption must be declared as an optional: an unguarded refresh rewrites the on-disk estate.json to plaintext during an in-memory serve")
        guard let inMemoryArm = source.range(of: "if inMemory {"),
              let elseArm = source.range(of: "} else {\n            // At-rest posture") else {
            Issue.record("ServeCommand no longer carries the in-memory arm or the on-disk else arm")
            return
        }
        let nilAssignPos = source.range(of: "encryption = nil")?.lowerBound
        #expect(
            nilAssignPos != nil
                && nilAssignPos! > inMemoryArm.lowerBound
                && nilAssignPos! < elseArm.lowerBound,
            "encryption = nil must be assigned strictly inside the if inMemory { arm, before the else: an unguarded refresh rewrites the on-disk estate.json to plaintext during an in-memory serve")
        let guardedCount = source.components(separatedBy: "if let encryption, try EstateManifestRefresh.refreshCurrent(").count - 1
        let totalCount = source.components(separatedBy: "EstateManifestRefresh.refreshCurrent(").count - 1
        #expect(
            guardedCount == totalCount && guardedCount >= 1,
            "every EstateManifestRefresh.refreshCurrent( call must be guarded by `if let encryption`: an unguarded refresh rewrites the on-disk estate.json to plaintext during an in-memory serve")
    }

    // The in-memory log line names the transient facts inline,
    // matching the shape of the Rust port which lists them in the same line.
    @Test func inMemoryLineCarriesTheTransientFacts() throws {
        let source = try serveCommandSource()
        #expect(
            source.contains("(transient: identity in memory, no federation, no charters, no Keychain writes)"),
            "the in-memory arm must report the transient facts inline as the Rust port does")
    }
}
