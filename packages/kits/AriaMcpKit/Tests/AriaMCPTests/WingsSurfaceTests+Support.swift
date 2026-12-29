// WingsSurfaceTests+Support.swift: the provisioned-estate harness and the
// result-text helpers the wing surface tests share.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

extension WingsSurfaceTests {

    // MARK: - Shared harness

    /// Provision a fresh GLK estate (seeds the seven default wings with their
    /// hint drawers in AI_Charter_Hint room) and return a wired ToolDispatcher.
    func makeProvisionedDispatcher() async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "wings-surface-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        let params = EstateProvisionParams(
            estateName: "Wings Surface Test Estate",
            kind: .glk,
            zoomWindowLow: 1,
            zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork",
            syncMode: .none, lifetime: .ephemeral
        )
        let handle = try await kit.provision(
            newDatabase: newDatabase, storage: storage, owner: owner, params: params,
            embeddingModels: [.deterministic], now: pinnedCaptureInstant)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        return (dispatcher, kit, handle)
    }

    /// Extract the `text` string from a textResult JSONValue.
    func text(of result: JSONValue) -> String {
        guard case let .object(obj) = result,
              case let .array(content)? = obj["content"],
              case let .object(first)? = content.first,
              case let .string(s)? = first["text"]
        else { return "" }
        return s
    }

    /// Extract estate_map content from a v2 response.
    ///
    /// The v2 estate_map stores map data in structuredContent.data.wings (not in
    /// the compact text block). This helper converts the structured wings/rooms
    /// data to the canonical "  WingName/\n    RoomName: N" text format so that
    /// assertions written against that format work correctly on the v2 surface.
    /// Falls back to the compact text block if structured content is absent.
    func estateMapText(of result: JSONValue) -> String {
        if let wings = result.objectValue?["structuredContent"]?.objectValue?["data"]?
                .objectValue?["wings"]?.arrayValue {
            var lines: [String] = []
            for wingVal in wings {
                guard let wingObj = wingVal.objectValue,
                      let name = wingObj["name"]?.stringValue,
                      !name.isEmpty,
                      let rooms = wingObj["rooms"]?.arrayValue
                else { continue }
                lines.append("  \(name)/")
                for roomVal in rooms {
                    guard let roomObj = roomVal.objectValue,
                          let roomName = roomObj["name"]?.stringValue,
                          let count = roomObj["memory_count"]?.integerValue
                    else { continue }
                    lines.append("    \(roomName): \(count)")
                }
            }
            return lines.joined(separator: "\n")
        }
        return text(of: result)
    }
}
