// CommunityBookmarkResolveTestsSupport.swift
//
// Fixtures shared by the CommunityBookmarkResolveTests files: the temp layout,
// folder and in-memory estate, and the reader for an import source's format reply.
// The outcome and reason fields are read with Mootx01TestSupport's structuredField.

import Testing
import Foundation
@testable import MootCommunityDaemon
import AriaMCP
import LocusKit
import Mootx01TestSupport
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib

// MARK: - Fixtures

/// A temp layout directory, a temp folder for the vault or export
/// destination, and an in-memory estate.
struct BookmarkScratch {
    let layoutURL: URL
    let folderURL: URL
    let kit: GeniusLocusKit
    let handle: EstateHandle

    init() async throws {
        let layout = FileManager.default.temporaryDirectory
            .appendingPathComponent("bm-layout-\(UUID().uuidString)", isDirectory: true)
        let folder = FileManager.default.temporaryDirectory
            .appendingPathComponent("bm-folder-\(UUID().uuidString)", isDirectory: true)
        layoutURL = layout
        folderURL = folder
        do {
            try FileManager.default.createDirectory(
                at: layout, withIntermediateDirectories: true,
                attributes: [.posixPermissions: 0o700]
            )
            try FileManager.default.createDirectory(
                at: folder, withIntermediateDirectories: true,
                attributes: [.posixPermissions: 0o700]
            )
            kit = GeniusLocusKit()
            let owner = OwnerCredentials(ownerIdentifier: "bookmark-tests-\(UUID())")
            let storage = InMemoryStorage(
                configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
            )
            _ = try await Estate.create(storage: storage, owner: owner, now: testNow)
            handle = try await kit.open(storage: storage, owner: owner, now: testNow)
        } catch {
            // A throwing init never returns a value, so the caller's defer cannot
            // run. Delete both directories here, on the throw path only.
            try? FileManager.default.removeItem(at: layout)
            try? FileManager.default.removeItem(at: folder)
            throw error
        }
    }

    func remove() {
        try? FileManager.default.removeItem(at: layoutURL)
        try? FileManager.default.removeItem(at: folderURL)
    }

    func makeObsidianCoordinator() -> CommunityObsidianCoordinator {
        CommunityObsidianCoordinator(
            layoutURL: layoutURL,
            kit: kit,
            handle: handle,
            watcherPollSeconds: 60,
            estatePollSeconds: 600,
            healthCheckSeconds: 60
        )
    }

    func makeTransferCoordinator() -> CommunityTransferCoordinator {
        CommunityTransferCoordinator(layoutURL: layoutURL, kit: kit, handle: handle)
    }

    /// Write a valid one-record MOOT JSON seed file in the layout directory.
    func writeSeedFile() throws -> URL {
        let url = layoutURL.appendingPathComponent("seed-\(UUID().uuidString).json")
        let doc: [String: Any] = [
            "format_version": 1,
            "name": "bookmark-seed",
            "records": [[
                "id": "rec-\(UUID().uuidString)",
                "content": "Bookmark test record",
                "event_time": "2026-01-01T00:00:00Z",
                "room": "inbox",
                "kind": "prose",
                "sensitivity": "normal",
                "exportability": "private",
            ]],
            "facts": [] as [Any],
            "tunnels": [] as [Any],
        ]
        try JSONSerialization.data(withJSONObject: doc).write(to: url)
        return url
    }
}

func formatField(_ result: JSONValue) -> (name: String, recognized: Bool)? {
    guard case .object(let obj) = result,
          case .object(let sc) = obj["structuredContent"],
          case .object(let format) = sc["format"],
          case .string(let name) = format["name"],
          case .bool(let recognized) = format["recognized"] else { return nil }
    return (name, recognized)
}
