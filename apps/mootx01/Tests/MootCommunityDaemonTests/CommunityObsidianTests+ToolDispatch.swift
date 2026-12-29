// CommunityObsidianTests+ToolDispatch.swift
//
// Obsidian continuous-sync endpoint tests: unknown argument fields fail closed
// (invalidParams), the six obsidian tools appear in communityToolList, and the tools
// without a coordinator answer blocked, refused, denied or missing.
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
import ServingLib

extension CommunityObsidianTests {
    // MARK: - unknown fields fail closed (invalidParams)

    @Test("C6-T11: unknown argument fields in obsidian tools return invalidParams")
    func unknownFieldsFailClosed() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }
        let dispatch = makeMockDispatch(scratch: scratch)

        // All Empty-argument endpoints reject unknown fields.
        let emptyTools = [
            "moot_community_obsidian_status",
            "moot_community_obsidian_authorization",
            "moot_community_obsidian_enable",
            "moot_community_obsidian_disable",
            "moot_community_obsidian_retry",
        ]
        for tool in emptyTools {
            await #expect(throws: JSONRPCError.self) {
                _ = try await dispatch.dispatch(
                    name: tool,
                    arguments: .object(["unknownField": .string("val")]), recallPolicy: .noGrant
                )
            }
        }

        // select_vault rejects unknown fields.
        await #expect(throws: JSONRPCError.self) {
            _ = try await dispatch.dispatch(
                name: "moot_community_obsidian_select_vault",
                arguments: .object([
                    "bookmark": .string("Ym9va21hcms="),
                    "displayName": .string("TV"),
                    "extraField": .string("oops"),
                ]), recallPolicy: .noGrant
            )
        }
    }

    // MARK: - six obsidian tools appear in tools/list

    @Test("C6-T12: six obsidian tools appear in communityToolList")
    func sixObsidianToolsInList() async throws {
        let scratch = try await ObsidianScratch()
        defer { scratch.remove() }
        let dispatch = makeMockDispatch(scratch: scratch)

        let names = dispatch.communityToolList.map { $0.name }
        let expected = [
            "moot_community_obsidian_status",
            "moot_community_obsidian_authorization",
            "moot_community_obsidian_select_vault",
            "moot_community_obsidian_enable",
            "moot_community_obsidian_disable",
            "moot_community_obsidian_retry",
        ]
        for name in expected {
            #expect(names.contains(name), "Tool '\(name)' not in tools/list")
        }
    }

    // MARK: - obsidian tools without coordinator return unavailable responses

    @Test("C6-T13: obsidian tools without coordinator return blocked/refused/denied/missing")
    func obsidianToolsWithoutCoordinator() async throws {
        let state = CommunityProviderState(
            instanceIdentifier: UUID(),
            estateIdentifier: UUID()
        )
        // Dispatch with NO obsidian coordinator injected.
        let dispatch = CommunityContractDispatch(state: state)

        // status → blocked
        let statusResult = try await dispatch.dispatch(
            name: "moot_community_obsidian_status",
            arguments: .object([:]), recallPolicy: .noGrant
        )
        #expect(structuredField(statusResult, "state") == "blocked")

        // authorization → missing
        let authResult = try await dispatch.dispatch(
            name: "moot_community_obsidian_authorization",
            arguments: .object([:]), recallPolicy: .noGrant
        )
        #expect(structuredField(authResult, "state") == "missing")

        // enable → refused
        let enableResult = try await dispatch.dispatch(
            name: "moot_community_obsidian_enable",
            arguments: .object([:]), recallPolicy: .noGrant
        )
        #expect(structuredField(enableResult, "outcome") == "refused")

        // disable → failed
        let disableResult = try await dispatch.dispatch(
            name: "moot_community_obsidian_disable",
            arguments: .object([:]), recallPolicy: .noGrant
        )
        #expect(structuredField(disableResult, "outcome") == "failed")

        // retry → refused
        let retryResult = try await dispatch.dispatch(
            name: "moot_community_obsidian_retry",
            arguments: .object([:]), recallPolicy: .noGrant
        )
        #expect(structuredField(retryResult, "outcome") == "refused")
    }
}
