// CommunityBookmarkResolveTests.swift
//
// How the community coordinators decode the bookmark bytes the app sends
// (S-492): a plain bookmark (`bookmarkData(options: [])`, no security scope)
// is resolved first; the UTF-8 file-URL form is the fallback; either way only
// a file URL is accepted. Covers vault select, import source, import plan,
// export destination and export plan.
//
// Integration: these tests create real temp directories and resolve real
// bookmarks of them. No Keychain, no security scope (R-326, R-332).
//
// This file holds the suite and the plain-bookmark acceptance tests;
// CommunityBookmarkResolveTests+NonBookmark.swift holds the denials of bytes that
// are not a bookmark or not a file URL; CommunityBookmarkResolveTestsSupport.swift
// holds the shared fixtures.

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import Mootx01TestSupport

/// A plain bookmark of `url`: no security scope, as the app sends it.
private func plainBookmark(_ url: URL) throws -> Data {
    try url.bookmarkData(options: [], includingResourceValuesForKeys: nil, relativeTo: nil)
}

/// A path with symlinks (/var -> /private/var) and trailing slashes normalized.
private func canonicalPath(_ url: URL) -> String {
    url.resolvingSymlinksInPath().standardizedFileURL.path
}

@Suite("Community bookmark resolve (integration)")
struct CommunityBookmarkResolveTests {

    // MARK: - Plain bookmarks are accepted on all five paths

    @Test("select_vault accepts a plain bookmark of a folder")
    func selectVaultAcceptsPlainBookmark() async throws {
        let scratch = try await BookmarkScratch()
        defer { scratch.remove() }
        let coord = scratch.makeObsidianCoordinator()

        let result = await coord.selectVault(bookmark: try plainBookmark(scratch.folderURL), displayName: "Vault")
        #expect(structuredField(result, "outcome") == "selected")
        let vaultURL = try #require(structuredField(result, "vaultURL").flatMap(URL.init(string:)))
        #expect(canonicalPath(vaultURL) == canonicalPath(scratch.folderURL))
    }

    @Test("select_vault follows a bookmarked folder that was moved")
    func selectVaultFollowsMovedFolder() async throws {
        let scratch = try await BookmarkScratch()
        defer { scratch.remove() }
        let moved = FileManager.default.temporaryDirectory
            .appendingPathComponent("bm-moved-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: moved) }
        let coord = scratch.makeObsidianCoordinator()

        let bookmark = try plainBookmark(scratch.folderURL)
        try FileManager.default.moveItem(at: scratch.folderURL, to: moved)

        let result = await coord.selectVault(bookmark: bookmark, displayName: "Moved")
        #expect(structuredField(result, "outcome") == "selected")
        let vaultURL = try #require(structuredField(result, "vaultURL").flatMap(URL.init(string:)))
        #expect(canonicalPath(vaultURL) == canonicalPath(moved))
    }

    @Test("importSource accepts a plain bookmark of a seed file")
    func importSourceAcceptsPlainBookmark() async throws {
        let scratch = try await BookmarkScratch()
        defer { scratch.remove() }
        let coord = scratch.makeTransferCoordinator()
        let seed = try scratch.writeSeedFile()

        let result = await coord.importSource(bookmark: try plainBookmark(seed), displayName: "Seed")
        #expect(structuredField(result, "outcome") == "selected")
        let format = try #require(formatField(result))
        #expect(format.name == "MOOT JSON")
        #expect(format.recognized == true)
    }

    @Test("importPlan accepts a plain bookmark of a seed file")
    func importPlanAcceptsPlainBookmark() async throws {
        let scratch = try await BookmarkScratch()
        defer { scratch.remove() }
        let coord = scratch.makeTransferCoordinator()
        let seed = try scratch.writeSeedFile()

        let result = await coord.importPlan(bookmark: try plainBookmark(seed), now: testNow)
        #expect(structuredField(result, "outcome") == "planned")
    }

    @Test("exportDestination accepts a plain bookmark of a folder")
    func exportDestinationAcceptsPlainBookmark() async throws {
        let scratch = try await BookmarkScratch()
        defer { scratch.remove() }
        let coord = scratch.makeTransferCoordinator()

        let result = await coord.exportDestination(bookmark: try plainBookmark(scratch.folderURL), fileName: "export.json")
        #expect(structuredField(result, "outcome") == "selected")
    }

    @Test("exportPlan accepts a plain bookmark of a folder")
    func exportPlanAcceptsPlainBookmark() async throws {
        let scratch = try await BookmarkScratch()
        defer { scratch.remove() }
        let coord = scratch.makeTransferCoordinator()

        let result = await coord.exportPlan(
            bookmark: try plainBookmark(scratch.folderURL), fileName: "export.json", scopeToken: "eligible-all",
            now: testNow
        )
        #expect(structuredField(result, "outcome") == "planned")
    }
}
