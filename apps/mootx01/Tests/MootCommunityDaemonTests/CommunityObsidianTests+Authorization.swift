// CommunityObsidianTests+Authorization.swift
//
// Obsidian continuous-sync endpoint tests: enable is refused without vault authorization,
// authorization is bound to the estate that selected the vault, and select_vault with an
// invalid bookmark is denied.
//
// Tests the obsidian tools registered through CommunityContractDispatch
// against a real in-memory estate (GeniusLocusKit + InMemoryStorage) and
// real temp vault directories so no on-disk estate state persists.

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import LocusKit
import GeniusLocusKit
import VaultKit
import PersistenceKit
import PersistenceKitInMemory
import Mootx01TestSupport

extension CommunityObsidianTests {
    // MARK: - authorization missing ⇒ enable refused

    @Test("C6-T1: authorization missing ⇒ enable refused with vault-authorization-missing")
    func authorizationMissingEnableRefused() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        // No vault selected → enable must be refused.
        let result = await coord.enable()
        let outcome = structuredField(result, "outcome")
        #expect(outcome == "refused", "Expected refused, got: \(String(describing: outcome))")
        let reason = structuredField(result, "reason")
        #expect(reason == "vault-authorization-missing")

        // Status should show blocked{vault-authorization-missing}.
        let status = await coord.status()
        let state = structuredField(status, "state")
        #expect(state == "blocked")
        let blockReason = structuredField(status, "reason")
        #expect(blockReason == "vault-authorization-missing")

        // Authorization should show missing.
        let auth = await coord.authorization()
        let authState = structuredField(auth, "state")
        #expect(authState == "missing")
    }

    @Test("authorization is bound to the estate that selected the vault")
    func authorizationFromAnotherEstateIsRefused() async throws {
        let estateA = try await ObsidianScratch()
        defer { estateA.remove() }
        let estateB = try await ObsidianScratch()
        defer { estateB.remove() }

        let coordinatorA = estateA.makeCoordinator()
        let selected = await coordinatorA.selectVault(
            bookmark: estateA.vaultBookmark,
            displayName: "Estate A Vault")
        #expect(structuredField(selected, "outcome") == "selected")

        let coordinatorB = CommunityObsidianCoordinator(
            layoutURL: estateA.layoutURL,
            kit: estateB.kit,
            handle: estateB.handle,
            watcherPollSeconds: 60,
            estatePollSeconds: 600,
            healthCheckSeconds: 1)

        #expect(structuredField(await coordinatorB.authorization(), "state") == "missing")
        let enabled = await coordinatorB.enable()
        #expect(structuredField(enabled, "outcome") == "refused")
        #expect(structuredField(enabled, "reason") == "vault-authorization-missing")
        #expect(countVaultMdFiles(estateA.vaultURL) == 0)
    }

    // MARK: - select_vault with invalid bookmark returns denied

    @Test("C6-T16: select_vault with invalid bookmark returns denied")
    func selectVaultInvalidBookmarkDenied() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        // Bookmark that decodes to a non-existent path.
        let badBookmark = Data("file:///no/such/path/\(UUID().uuidString)".utf8)
        let result = await coord.selectVault(bookmark: badBookmark, displayName: "Bad")
        let outcome = structuredField(result, "outcome")
        #expect(outcome == "denied")
        let reason = structuredField(result, "reason")
        #expect(reason == "vault-authorization-missing")
    }
}
