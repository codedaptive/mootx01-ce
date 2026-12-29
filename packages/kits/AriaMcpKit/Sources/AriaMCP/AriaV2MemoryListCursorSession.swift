// The memory-list cursor session: opaque, bounded, expiring cursor references.

import AriaMCPWire
import CryptoKit
import Foundation
import PersistenceKit

/// Opaque temporary cursor references. The session never retains row bodies or
/// a prior snapshot: every continuation receives a new complete state from the
/// injected provider and revalidates its cryptographic revision first.
public actor AriaV2MemoryListCursorSession {
    public static let absoluteTTL: TimeInterval = 10 * 60
    public static let maximumPerAuthorizationContext = 32
    public static let maximumServerReferences = 256
    public static let maximumRetainedBytes = 16 * 1024 * 1024

    struct Scope: Sendable, Equatable {
        let estateID: UUID
        let wing: String
        let room: String?
        let filter: String?
        let order = "event_time_ms_desc_memory_id_bytes_asc"
    }

    private struct Entry: Sendable {
        let scope: Scope
        let authorization: AriaV2MemoryListAuthorization
        let revision: String
        let lastMemoryID: UUID
        let expiresAt: Date
        var lastAccessedAt: Date

        var byteCount: Int {
            128
                + scope.wing.utf8.count
                + (scope.room?.utf8.count ?? 0)
                + (scope.filter?.utf8.count ?? 0)
                + authorization.callerID.utf8.count
                + authorization.contextID.utf8.count
                + authorization.policyVersion.utf8.count
                + revision.utf8.count
        }
    }

    private var entries: [String: Entry] = [:]

    public init() {}

    func resume(
        cursor: String,
        scope: Scope,
        authorization: AriaV2MemoryListAuthorization,
        revision: String,
        now: Date
    ) throws -> UUID {
        evictExpired(now: now)
        guard var entry = entries[cursor] else { throw AriaV2MemoryListCursorError.expired }
        guard entry.scope == scope, entry.authorization == authorization else {
            throw AriaV2MemoryListCursorError.mismatch
        }
        guard entry.revision == revision else { throw AriaV2MemoryListCursorError.stale }
        entry.lastAccessedAt = now
        entries[cursor] = entry
        return entry.lastMemoryID
    }

    func retain(
        scope: Scope,
        authorization: AriaV2MemoryListAuthorization,
        revision: String,
        lastMemoryID: UUID,
        now: Date
    ) throws -> String {
        evictExpired(now: now)
        let token = UUID().uuidString.lowercased()
        let entry = Entry(
            scope: scope,
            authorization: authorization,
            revision: revision,
            lastMemoryID: lastMemoryID,
            expiresAt: now.addingTimeInterval(Self.absoluteTTL),
            lastAccessedAt: now)
        guard entry.byteCount <= Self.maximumRetainedBytes else {
            throw AriaV2MemoryListCursorError.retainedStateLimit
        }
        evictForContextIfNeeded(authorization: authorization)
        evictForServerIfNeeded()
        evictForBytesIfNeeded(adding: entry.byteCount)
        guard entries.count < Self.maximumServerReferences,
              entries.values.filter({ $0.authorization == authorization }).count < Self.maximumPerAuthorizationContext,
              retainedByteCount + entry.byteCount <= Self.maximumRetainedBytes else {
            throw AriaV2MemoryListCursorError.retainedStateLimit
        }
        entries[token] = entry
        return token
    }

    public func retainedReferenceCount() -> Int { entries.count }

    private var retainedByteCount: Int { entries.values.reduce(0) { $0 + $1.byteCount } }

    private func evictExpired(now: Date) {
        entries = entries.filter { now < $0.value.expiresAt }
    }

    private func evictForContextIfNeeded(authorization: AriaV2MemoryListAuthorization) {
        while entries.values.filter({ $0.authorization == authorization }).count >= Self.maximumPerAuthorizationContext,
              let token = leastRecentlyUsedToken(where: { $0.authorization == authorization }) {
            entries[token] = nil
        }
    }

    private func evictForServerIfNeeded() {
        while entries.count >= Self.maximumServerReferences,
              let token = leastRecentlyUsedToken(where: { _ in true }) {
            entries[token] = nil
        }
    }

    private func evictForBytesIfNeeded(adding byteCount: Int) {
        while retainedByteCount + byteCount > Self.maximumRetainedBytes,
              let token = leastRecentlyUsedToken(where: { _ in true }) {
            entries[token] = nil
        }
    }

    private func leastRecentlyUsedToken(where predicate: (Entry) -> Bool) -> String? {
        entries
            .filter { predicate($0.value) }
            .min { lhs, rhs in
                if lhs.value.lastAccessedAt == rhs.value.lastAccessedAt { return lhs.key < rhs.key }
                return lhs.value.lastAccessedAt < rhs.value.lastAccessedAt
            }?
            .key
    }
}
