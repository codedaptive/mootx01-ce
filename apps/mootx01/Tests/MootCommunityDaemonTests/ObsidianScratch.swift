// ObsidianScratch.swift
//
// The per-test scratch the CommunityObsidianTests*.swift files share: an in-memory estate
// and a real temp vault directory.

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import LocusKit
import Mootx01TestSupport
import GeniusLocusKit
import VaultKit
import PersistenceKit
import PersistenceKitInMemory

// MARK: - Test infrastructure

/// Per-test scratch with an in-memory estate + a real temp vault directory.
struct ObsidianScratch {
    let layoutURL: URL
    let vaultURL: URL
    let kit: GeniusLocusKit
    let handle: EstateHandle

    init() async throws {
        // Layout directory for sidecar JSON files (sidecars are written under it).
        let layout = FileManager.default.temporaryDirectory
            .appendingPathComponent("c6-layout-\(UUID().uuidString)", isDirectory: true)
        // Vault directory.
        let vault = FileManager.default.temporaryDirectory
            .appendingPathComponent("c6-vault-\(UUID().uuidString)", isDirectory: true)
        layoutURL = layout
        vaultURL = vault
        do {
            try FileManager.default.createDirectory(
                at: layout, withIntermediateDirectories: true,
                attributes: [.posixPermissions: 0o700]
            )
            try FileManager.default.createDirectory(
                at: vault, withIntermediateDirectories: true,
                attributes: [.posixPermissions: 0o700]
            )

            // In-memory estate (same pattern as VaultResidentServiceTests).
            kit = GeniusLocusKit()
            let owner = OwnerCredentials(ownerIdentifier: "obsidian-tests-\(UUID())")
            let storage = InMemoryStorage(
                configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
            )
            _ = try await Estate.create(storage: storage, owner: owner, now: testNow)
            handle = try await kit.open(storage: storage, owner: owner, now: testNow)
        } catch {
            // A throwing init never returns a value, so the caller's defer cannot
            // run. Delete both directories here, on the throw path only.
            try? FileManager.default.removeItem(at: layout)
            try? FileManager.default.removeItem(at: vault)
            throw error
        }
    }

    func remove() {
        try? FileManager.default.removeItem(at: layoutURL)
        try? FileManager.default.removeItem(at: vaultURL)
    }

    /// Construct a coordinator with fast poll intervals for testing.
    func makeCoordinator() -> CommunityObsidianCoordinator {
        CommunityObsidianCoordinator(
            layoutURL: layoutURL,
            kit: kit,
            handle: handle,
            watcherPollSeconds: 60,   // no watcher events needed for most tests
            estatePollSeconds: 600,   // no background estate poll during test
            healthCheckSeconds: 1     // fast health-check for vault-loss detection
        )
    }

    /// UTF-8 bytes of the vault URL, used as the bookmark data.
    var vaultBookmark: Data {
        Data(vaultURL.absoluteString.utf8)
    }

    /// Base64 string of the vault URL (wire format for obsidian_select_vault).
    var vaultBookmarkBase64: String {
        vaultBookmark.base64EncodedString()
    }
}
