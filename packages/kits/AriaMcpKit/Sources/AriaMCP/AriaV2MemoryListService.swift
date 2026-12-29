// The `moot_memory_list` service (AriaV2MemoryListService) and its refusals.
// Row projection and the revision hash are in AriaV2MemoryListService+Revision.swift.

import AriaMCPWire
import CryptoKit
import Foundation
import PersistenceKit
import ServingLib

/// Typed list service over an injected snapshot provider; the selected v2
/// surface wires the production interpreter.
public struct AriaV2MemoryListService: Sendable {
    public let provider: any AriaV2MemoryListSnapshotProvider
    public let cursorSession: AriaV2MemoryListCursorSession
    public let defaultEstateID: UUID
    public let authorization: AriaV2MemoryListAuthorization
    public let now: @Sendable () -> Date

    public init(
        provider: any AriaV2MemoryListSnapshotProvider,
        cursorSession: AriaV2MemoryListCursorSession,
        defaultEstateID: UUID,
        authorization: AriaV2MemoryListAuthorization,
        now: @escaping @Sendable () -> Date = { Date() }
    ) {
        self.provider = provider
        self.cursorSession = cursorSession
        self.defaultEstateID = defaultEstateID
        self.authorization = authorization
        self.now = now
    }

    public func list(arguments: JSONValue) async throws -> JSONValue {
        try await list(AriaV2MemoryListRequest(arguments: arguments))
    }

    public func list(_ request: AriaV2MemoryListRequest) async throws -> JSONValue {
        let estateID = request.estateID ?? defaultEstateID
        guard estateID == defaultEstateID else {
            return AriaV2Envelope.refusal(tool: "moot_memory_list", error: .init(
                code: "invalid_argument",
                message: "The requested estate is not available to this caller.",
                retryable: false))
        }
        let scope = AriaV2MemoryListCursorSession.Scope(
            estateID: estateID, wing: request.wing, room: request.room, filter: request.filter)
        let snapshot: AriaV2MemoryListSnapshot
        do {
            snapshot = try await provider.immutableAuthorizedSnapshot(
                estateID: estateID, wing: request.wing, room: request.room,
                filter: request.filter, authorization: authorization)
        } catch let error as InventorySnapshotError {
            return inventoryTooLarge(error)
        } catch {
            return refusal(code: "inventory_unavailable", message: "The complete authorized memory inventory is unavailable.", retryable: true)
        }
        guard snapshot.estateID == estateID else {
            return refusal(code: "inventory_unavailable", message: "The complete authorized memory inventory is unavailable.", retryable: true)
        }

        // Newest event first, compared at the millisecond the estate stores for each
        // instant. Two instants that store the same millisecond are a tie, and the
        // tie is broken by memory_id UUID bytes ascending. Comparing full-precision
        // instants would order rows that the wire cannot show as different, so the
        // stored millisecond is part of the contract.
        let rows = snapshot.rows.sorted { lhs, rhs in
            let lhsMilliseconds = Self.wholeMilliseconds(lhs.eventTime)
            let rhsMilliseconds = Self.wholeMilliseconds(rhs.eventTime)
            if lhsMilliseconds != rhsMilliseconds {
                return lhsMilliseconds > rhsMilliseconds
            }
            return Self.uuidBytes(lhs.memoryID).lexicographicallyPrecedes(Self.uuidBytes(rhs.memoryID))
        }
        guard Set(rows.map(\.memoryID)).count == rows.count else {
            return refusal(code: "inventory_unavailable", message: "The complete authorized memory inventory is unavailable.", retryable: true)
        }
        let revision = Self.revision(scope: scope, authorization: authorization, snapshot: snapshot, rows: rows)
        let current = now()
        let start: Int
        if let cursor = request.cursor {
            do {
                let lastID = try await cursorSession.resume(
                    cursor: cursor, scope: scope, authorization: authorization,
                    revision: revision, now: current)
                guard let index = rows.firstIndex(where: { $0.memoryID == lastID }) else {
                    return refusal(code: "cursor_stale", message: "The memory list changed; restart enumeration.", retryable: true)
                }
                start = index + 1
            } catch let error as AriaV2MemoryListCursorError {
                return cursorRefusal(error)
            }
        } else {
            start = 0
        }

        let end = min(start + request.limit, rows.count)
        let page = Array(rows[start..<end])
        let hasMore = end < rows.count
        var data: [String: JSONValue] = [
            "memories": .array(page.map(Self.project)),
            "has_more": .bool(hasMore),
            "revision": .string(revision),
        ]
        if hasMore, let last = page.last {
            do {
                data["next_cursor"] = .string(try await cursorSession.retain(
                    scope: scope, authorization: authorization, revision: revision,
                    lastMemoryID: last.memoryID, now: current))
            } catch let error as AriaV2MemoryListCursorError {
                return cursorRefusal(error)
            }
        }
        return AriaV2Envelope.success(
            tool: AriaV2MemoryListRequest.toolName,
            effect: .read,
            data: .object(data),
            meta: ["completeness": .string("incomplete")],
            compactText: "Enumerated \(page.count) authorized memories from a complete current inventory.")
    }

    private func cursorRefusal(_ error: AriaV2MemoryListCursorError) -> JSONValue {
        switch error {
        case .expired:
            return refusal(code: "cursor_expired", message: "The memory-list cursor expired; restart enumeration.", retryable: true)
        case .mismatch:
            return refusal(code: "cursor_mismatch", message: "The cursor does not match this memory-list scope or authorization context; restart enumeration.", retryable: true)
        case .stale:
            return refusal(code: "cursor_stale", message: "The memory list changed; restart enumeration.", retryable: true)
        case .retainedStateLimit:
            return refusal(code: "cursor_unavailable", message: "A memory-list cursor could not be retained; restart enumeration.", retryable: true)
        }
    }

    private func inventoryTooLarge(_ error: InventorySnapshotError) -> JSONValue {
        _ = error
        return refusal(code: "inventory_too_large", message: "The complete authorized memory inventory exceeds the snapshot limit.", retryable: true)
    }

    private func refusal(code: String, message: String, retryable: Bool) -> JSONValue {
        AriaV2Envelope.refusal(
            tool: AriaV2MemoryListRequest.toolName,
            error: .init(code: code, message: message, retryable: retryable,
                         recovery: .object(["action": .string("restart")])) )
    }
}
