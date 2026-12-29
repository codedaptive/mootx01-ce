// CommunityBookmarkResolveTests+NonBookmark.swift
//
// Bytes that are neither a bookmark nor a file URL, and UTF-8 text that is not a
// file URL, are denied (or fail to plan) on the community bookmark paths.

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import Mootx01TestSupport

/// Bytes that are neither a bookmark nor valid UTF-8.
private let nonUTF8NonBookmark = Data("bplist00".utf8) + Data([0xFF, 0xFE, 0x80, 0xC0, 0x00, 0x01])

extension CommunityBookmarkResolveTests {

    // MARK: - Bytes that are neither a bookmark nor a file URL

    @Test("select_vault denies non-bookmark, non-UTF-8 bytes and selects a UTF-8 file URL")
    func vaultSelectDeniesBytesThatAreNotABookmarkOrFileURL() async throws {
        #expect(String(data: nonUTF8NonBookmark, encoding: .utf8) == nil)
        let scratch = try await BookmarkScratch()
        defer { scratch.remove() }
        let coord = scratch.makeObsidianCoordinator()

        let denied = await coord.selectVault(bookmark: nonUTF8NonBookmark, displayName: "Invalid")
        #expect(structuredField(denied, "outcome") == "denied")
        #expect(structuredField(denied, "reason") == "vault-authorization-missing")

        let selected = await coord.selectVault(
            bookmark: Data(scratch.folderURL.absoluteString.utf8), displayName: "Vault"
        )
        #expect(structuredField(selected, "outcome") == "selected")
    }

    @Test("importSource denies non-bookmark, non-UTF-8 bytes and selects a missing file URL as unknown")
    func importSourceDeniesBytesThatAreNotABookmarkOrFileURL() async throws {
        #expect(String(data: nonUTF8NonBookmark, encoding: .utf8) == nil)
        let scratch = try await BookmarkScratch()
        defer { scratch.remove() }
        let coord = scratch.makeTransferCoordinator()

        let denied = await coord.importSource(bookmark: nonUTF8NonBookmark, displayName: "Invalid")
        #expect(structuredField(denied, "outcome") == "denied")
        #expect(structuredField(denied, "reason") == "permission-revoked")

        let missing = URL(fileURLWithPath: "/no/such/\(UUID().uuidString).json")
        let selected = await coord.importSource(bookmark: Data(missing.absoluteString.utf8), displayName: "Missing")
        #expect(structuredField(selected, "outcome") == "selected")
        let format = try #require(formatField(selected))
        #expect(format.name == "Unknown")
        #expect(format.recognized == false)
    }

    @Test("exportDestination denies non-bookmark, non-UTF-8 bytes and selects a UTF-8 directory URL")
    func exportDestinationDeniesBytesThatAreNotABookmarkOrFileURL() async throws {
        #expect(String(data: nonUTF8NonBookmark, encoding: .utf8) == nil)
        let scratch = try await BookmarkScratch()
        defer { scratch.remove() }
        let coord = scratch.makeTransferCoordinator()

        let denied = await coord.exportDestination(bookmark: nonUTF8NonBookmark, fileName: "export.json")
        #expect(structuredField(denied, "outcome") == "denied")
        #expect(structuredField(denied, "reason") == "permission-revoked")

        let selected = await coord.exportDestination(
            bookmark: Data(scratch.folderURL.absoluteString.utf8), fileName: "export.json"
        )
        #expect(structuredField(selected, "outcome") == "selected")
    }

    @Test("importPlan fails on non-bookmark, non-UTF-8 bytes")
    func importPlanFailsOnBytesThatAreNotABookmarkOrFileURL() async throws {
        let scratch = try await BookmarkScratch()
        defer { scratch.remove() }
        let coord = scratch.makeTransferCoordinator()

        let result = await coord.importPlan(bookmark: nonUTF8NonBookmark, now: testNow)
        #expect(structuredField(result, "outcome") == "failed")
        #expect(structuredField(result, "reason") == "unexpected-failure")
    }

    @Test("exportPlan fails on non-bookmark, non-UTF-8 bytes")
    func exportPlanFailsOnBytesThatAreNotABookmarkOrFileURL() async throws {
        let scratch = try await BookmarkScratch()
        defer { scratch.remove() }
        let coord = scratch.makeTransferCoordinator()

        let result = await coord.exportPlan(
            bookmark: nonUTF8NonBookmark, fileName: "export.json", scopeToken: "eligible-all",
            now: testNow
        )
        #expect(structuredField(result, "outcome") == "failed")
        #expect(structuredField(result, "reason") == "unexpected-failure")
    }

    // MARK: - A URL that is not a file URL is denied on import

    @Test("importSource denies UTF-8 text that is not a file URL")
    func importSourceDeniesUtf8TextThatIsNotAFileURL() async throws {
        let scratch = try await BookmarkScratch()
        defer { scratch.remove() }
        let coord = scratch.makeTransferCoordinator()

        for text in ["bplist00-\(UUID().uuidString)", "https://example.com/seed.json"] {
            #expect(URL(string: text)?.isFileURL != true)
            let result = await coord.importSource(bookmark: Data(text.utf8), displayName: "Non-file URL")
            #expect(structuredField(result, "outcome") == "denied", "\(text)")
            #expect(structuredField(result, "reason") == "permission-revoked", "\(text)")
        }
    }

    @Test("importPlan fails on UTF-8 text that is not a file URL")
    func importPlanFailsOnUtf8TextThatIsNotAFileURL() async throws {
        let scratch = try await BookmarkScratch()
        defer { scratch.remove() }
        let coord = scratch.makeTransferCoordinator()

        let result = await coord.importPlan(bookmark: Data("https://example.com/seed.json".utf8), now: testNow)
        #expect(structuredField(result, "outcome") == "failed")
        #expect(structuredField(result, "reason") == "unexpected-failure")
    }
}
