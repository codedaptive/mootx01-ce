// CommunityObsidianTests+StatusShape.swift
//
// Obsidian continuous-sync endpoint tests: status checkpointAt and recordCount pairing,
// and valid MCP structured-result shapes from all six endpoints.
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
import ServingLib

/// Assert content array is a non-empty text frame (wire shape invariant).
private func assertContentFrame(_ result: JSONValue) -> Bool {
    guard case .object(let obj) = result,
          case .array(let content) = obj["content"],
          !content.isEmpty,
          case .object(let frame) = content[0],
          case .string("text") = frame["type"],
          case .string = frame["text"] else { return false }
    return true
}

extension CommunityObsidianTests {
    // MARK: - status invariants (checkpointAt/recordCount pairing)

    @Test("C6-T9: status invariants — checkpointAt and recordCount both present or both absent")
    func statusCheckpointInvariants() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        // No vault selected: checkpointAt and recordCount should both be absent.
        let blocked = await coord.status()
        assertCheckpointPairing(blocked, label: "blocked (no auth)")

        // Select vault (no sync yet): still no checkpoint.
        _ = await coord.selectVault(bookmark: scratch.vaultBookmark, displayName: "TV")
        let paused = await coord.status()
        assertCheckpointPairing(paused, label: "paused (no sync)")

        // Enable and resync.
        _ = await coord.enable()
        await awaitObsidianStatus(coord)
        let running = await coord.status()
        assertCheckpointPairing(running, label: "after resync")

        _ = await coord.disable()
        let disabled = await coord.status()
        assertCheckpointPairing(disabled, label: "disabled")
    }

    // MARK: - contract shape validation for all six endpoints

    @Test("C6-T10: all six obsidian endpoints return valid MCP structured-result shapes")
    func allEndpointsReturnValidShapes() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }
        let coord = scratch.makeCoordinator()

        // Test each endpoint and verify MCP shape.
        let responses = [
            await coord.status(),
            await coord.authorization(),
            await coord.selectVault(
                bookmark: scratch.vaultBookmark,
                displayName: "TestVault"
            ),
            await coord.enable(),
            await coord.disable(),
            await coord.retry(),
        ]

        for (i, resp) in responses.enumerated() {
            #expect(assertContentFrame(resp),
                    "Response \(i) missing valid content frame: \(resp)")
            // structuredContent must have a discriminator field.
            guard case .object(let obj) = resp,
                  case .object(let sc) = obj["structuredContent"] else {
                Issue.record("Response \(i) missing structuredContent")
                continue
            }
            let hasState = sc["state"] != nil
            let hasOutcome = sc["outcome"] != nil
            #expect(hasState || hasOutcome,
                    "Response \(i) structuredContent missing 'state' or 'outcome' discriminator")
        }
    }
}
