// AriaV2MemoryListTests+CursorBinding.swift: cursors bound to state, scope and filter, their expiry and retention caps, and strict requests.
import CryptoKit
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKitInMemory
import PersistenceKit
import Testing
import ServingLib
@testable import AriaMCP

extension AriaV2MemoryListTests {
    @Test func changedFullStateAndScopeMismatchesRefuseWithoutAPartialPage() async throws {
        let provider = FakeSnapshotProvider(snapshot: .init(
            estateID: estateID, authorizationGeneration: "g1",
            rows: [row(firstID, subject: "first"), row(secondID, subject: "second")]))
        let session = AriaV2MemoryListCursorSession()
        let first = try await service(provider: provider, session: session).list(arguments: .object([
            "wing": .string("Agentic Memory"), "limit": .integer(1),
        ]))
        let cursor = try #require(first.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["next_cursor"]?.stringValue)

        await provider.replace(.init(
            estateID: estateID, authorizationGeneration: "g2",
            rows: [row(firstID, subject: "first changed"), row(secondID, subject: "second")]))
        let stale = try await service(provider: provider, session: session).list(arguments: .object([
            "wing": .string("Agentic Memory"), "limit": .integer(1), "cursor": .string(cursor),
        ]))
        let staleStructured = stale.objectValue?["structuredContent"]?.objectValue
        #expect(staleStructured?["error"]?.objectValue?["code"] == .string("cursor_stale"))
        #expect(staleStructured?["data"] == nil)

        await provider.replace(.init(
            estateID: estateID, authorizationGeneration: "g1",
            rows: [row(firstID, subject: "first"), row(secondID, subject: "second")]))
        let mismatch = try await service(provider: provider, session: session).list(arguments: .object([
            "wing": .string("Other wing"), "limit": .integer(1), "cursor": .string(cursor),
        ]))
        #expect(mismatch.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("cursor_mismatch"))

        let authorizationMismatch = try await service(
            provider: provider, session: session, authorization: authorization("other-context")
        ).list(arguments: .object([
            "wing": .string("Agentic Memory"), "limit": .integer(1), "cursor": .string(cursor),
        ]))
        #expect(authorizationMismatch.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("cursor_mismatch"))
    }

    /// A cursor minted under `filter: "exportable"` pages on under that filter
    /// and is refused when the next call drops it or swaps it for the other
    /// filter, so a page can never silently change selector mid-walk.
    @Test func exportableFilterCursorIsBoundToItsFilter() async throws {
        let provider = FakeSnapshotProvider(snapshot: .init(
            estateID: estateID, authorizationGeneration: "g1",
            rows: [row(firstID, subject: "first"), row(secondID, subject: "second")]))
        let session = AriaV2MemoryListCursorSession()
        let first = try await service(provider: provider, session: session).list(arguments: .object([
            "wing": .string("Agentic Memory"), "filter": .string("exportable"), "limit": .integer(1),
        ]))
        let firstData = try #require(first.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(firstData["has_more"] == .bool(true))
        let cursor = try #require(firstData["next_cursor"]?.stringValue)

        let same = try await service(provider: provider, session: session).list(arguments: .object([
            "wing": .string("Agentic Memory"), "filter": .string("exportable"),
            "limit": .integer(1), "cursor": .string(cursor),
        ]))
        let sameData = try #require(same.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(sameData["memories"]?.arrayValue?.first?.objectValue?["memory_id"] == .string(secondID.uuidString.lowercased()))

        for other in [nil, "missing_subject"] as [String?] {
            var args: [String: JSONValue] = [
                "wing": .string("Agentic Memory"), "limit": .integer(1), "cursor": .string(cursor),
            ]
            if let other { args["filter"] = .string(other) }
            let refused = try await service(provider: provider, session: session).list(arguments: .object(args))
            #expect(refused.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("cursor_mismatch"))
        }
    }

    @Test func cursorExpiryAndRetentionCapsUseAbsoluteTTLThenLRU() async throws {
        let session = AriaV2MemoryListCursorSession()
        let scope = AriaV2MemoryListCursorSession.Scope(
            estateID: estateID, wing: "Agentic Memory", room: nil, filter: nil)
        let auth = authorization()
        for index in 0..<33 {
            _ = try await session.retain(
                scope: scope, authorization: auth, revision: "r\(index)",
                lastMemoryID: firstID, now: now.addingTimeInterval(TimeInterval(index)))
        }
        #expect(await session.retainedReferenceCount() == 32)

        for index in 0..<257 {
            _ = try await session.retain(
                scope: scope, authorization: authorization("context-\(index)"), revision: "s\(index)",
                lastMemoryID: secondID, now: now.addingTimeInterval(TimeInterval(100 + index)))
        }
        #expect(await session.retainedReferenceCount() == 256)

        let oversizedScope = AriaV2MemoryListCursorSession.Scope(
            estateID: estateID, wing: "Agentic Memory", room: nil,
            filter: String(repeating: "x", count: AriaV2MemoryListCursorSession.maximumRetainedBytes))
        await #expect(throws: AriaV2MemoryListCursorError.retainedStateLimit) {
            _ = try await session.retain(
                scope: oversizedScope, authorization: auth, revision: "too-large",
                lastMemoryID: thirdID, now: now)
        }

        let provider = FakeSnapshotProvider(snapshot: .init(
            estateID: estateID, authorizationGeneration: "g1",
            rows: [row(firstID, subject: "first"), row(secondID, subject: "second")]))
        let expirySession = AriaV2MemoryListCursorSession()
        let initial = try await service(provider: provider, session: expirySession).list(arguments: .object([
            "wing": .string("Agentic Memory"), "limit": .integer(1),
        ]))
        let cursor = try #require(initial.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["next_cursor"]?.stringValue)
        let expired = try await service(
            provider: provider, session: expirySession,
            now: now.addingTimeInterval(AriaV2MemoryListCursorSession.absoluteTTL)).list(arguments: .object([
                "wing": .string("Agentic Memory"), "limit": .integer(1), "cursor": .string(cursor),
            ]))
        #expect(expired.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("cursor_expired"))
    }

    @Test func requestIsStrictAndSnapshotLimitFailureHasNoPage() async throws {
        let emptyRoom = try AriaV2MemoryListRequest(arguments: .object([
            "wing": .string("Agentic Memory"), "room": .string(""), "filter": .string("missing_subject"),
        ]))
        #expect(emptyRoom.room == nil)
        #expect(emptyRoom.filter == "missing_subject")
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2MemoryListRequest(arguments: .object([
                "wing": .string("Agentic Memory"), "unexpected": .bool(true),
            ]))
        }
        #expect(throws: JSONRPCError.self) {
            _ = try AriaV2MemoryListRequest(arguments: .object([
                "wing": .string("Agentic Memory"), "filter": .string("all"),
            ]))
        }
        let provider = FakeSnapshotProvider(error: .rowLimitExceeded(table: "drawers", limit: 250_000))
        let result = try await service(provider: provider).list(arguments: .object([
            "wing": .string("Agentic Memory"),
        ]))
        let structured = result.objectValue?["structuredContent"]?.objectValue
        #expect(structured?["error"]?.objectValue?["code"] == .string("inventory_too_large"))
        #expect(structured?["data"] == nil)
    }

    @Test func listFilterAcceptsExportableAndNamesBothValuesOnRefusal() throws {
        let exportable = try AriaV2MemoryListRequest(arguments: .object([
            "wing": .string("Agentic Memory"), "filter": .string("exportable"),
        ]))
        #expect(exportable.filter == "exportable")
        do {
            _ = try AriaV2MemoryListRequest(arguments: .object([
                "wing": .string("Agentic Memory"), "filter": .string("all"),
            ]))
            Issue.record("filter 'all' must be refused")
        } catch let error as JSONRPCError {
            #expect(error.message == "Argument 'filter' must be 'missing_subject' or 'exportable' when supplied.")
            let data = error.data?.objectValue
            #expect(data?["allowed"] == .array([.string("exportable"), .string("missing_subject")]))
            #expect(data?["correction"] == .string("use 'missing_subject' or 'exportable' as the filter value"))
        }
    }
}
