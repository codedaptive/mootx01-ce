// ObserverFixtures.swift
//
// The rolled-back error, the never-dialled URL and the ordered-marker waits
// of PostgreSQLObserverTests (PostgreSQLObserverTests.swift).

@testable import PersistenceKitPostgreSQL
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQLTestSupport
import Testing

/// The error a rolled-back transaction block throws.
struct PGObserverRolledBack: Error {}

/// A URL that is never dialled. The server-free cases build a storage on it and
/// never open it, so the pool never connects.
let pgObserverUnusedURL = "postgresql://127.0.0.1:1/unused"

/// Read through the ordered marker, including it, so missing or surplus changes
/// are decided by delivery order rather than by an absence window.
func pgObserverAwait<Element: Sendable>(
    _ stream: AsyncStream<Element>, until isMarker: (Element) -> Bool
) async -> [Element] {
    var changes: [Element] = []
    for await change in stream {
        changes.append(change)
        if isMarker(change) { return changes }
    }
    Issue.record("the observer stream ended before its ordered marker")
    return changes
}

/// Inject a marker matching this subscription and return every change before it.
func pgObserverAwait(
    _ stream: AsyncStream<TableChange>, on storage: PostgreSQLStorage,
    table: String = "items", event: StorageEvent = .insert
) async -> [TableChange] {
    let marker = UUID()
    storage.backend.observerRegistry.deliver(.row(TableChange(table: table, event: event, rowKey: marker)))
    return Array(await pgObserverAwait(stream, until: { $0.rowKey == marker }).dropLast())
}

/// Inject a blob marker and return every change before it.
func pgObserverAwait(
    _ stream: AsyncStream<BlobChange>, on storage: PostgreSQLStorage
) async -> [BlobChange] {
    let marker = "observer-marker-\(UUID().uuidString)"
    storage.backend.observerRegistry.deliver(.blob(BlobChange(key: marker, event: .put)))
    return Array(await pgObserverAwait(stream, until: { $0.key == marker }).dropLast())
}

/// A one-line description of a pending change, so a case can compare order and content.
func pgObserverDescribe(_ change: PostgreSQLPendingChange) -> String {
    switch change {
    case .row(let row): return "row \(row.table) \(row.event) \(row.rowKey?.uuidString ?? "none")"
    case .blob(let blob): return "blob \(blob.key) \(blob.event)"
    }
}
