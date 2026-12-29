// InMemoryStateActor+Blob.swift
//
// Blob operations on the state actor.

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    func putBlob(_ key: BlobKey, bytes: Data) async {
        let counted = await admitWrite()
        defer { if counted { writeFinished() } }
        state.blobs[key] = bytes
        state.blobTableExists = true
        // Buffer the notification when inside a transaction.
        // Notify blob subscribers so the incremental replication session can
        // track which keys became dirty since the last sync run. Buffering
        // ensures rolled-back puts are never delivered to observers.
        let change = BlobChange(key: key, event: .put, bytes: bytes)
        if isBufferingNotifications {
            pendingBlobNotifications.append(change)
        } else if let registry = observerRegistry {
            await registry.notifyBlob(change)
        }
    }

    func getBlob(_ key: BlobKey) -> Data? { state.blobs[key] }

    func deleteBlob(_ key: BlobKey) async {
        let counted = await admitWrite()
        defer { if counted { writeFinished() } }
        state.blobs.removeValue(forKey: key)
        // Buffer the notification when inside a transaction.
        // Mirrors the put path.
        let change = BlobChange(key: key, event: .delete, bytes: nil)
        if isBufferingNotifications {
            pendingBlobNotifications.append(change)
        } else if let registry = observerRegistry {
            await registry.notifyBlob(change)
        }
    }

    func blobExists(_ key: BlobKey) -> Bool { state.blobs[key] != nil }
    func blobSize(_ key: BlobKey) -> Int? { state.blobs[key]?.count }
    func listBlobKeys() -> [BlobKey] { Array(state.blobs.keys) }
}
