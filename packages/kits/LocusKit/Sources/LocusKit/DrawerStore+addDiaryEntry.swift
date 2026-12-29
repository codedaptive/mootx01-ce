// DrawerStore+addDiaryEntry.swift
//
// `addDiaryEntry`: Insert a diary entry.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Insert a diary entry. Conflicting ids surface as duplicateKey.
    public func addDiaryEntry(_ e: DiaryEntry) async throws {
        try Self.validateNonEmpty(e.agentName, label: "agentName")
        try Self.validateNonEmpty(e.entry, label: "entry")
        try Self.validateNonEmpty(e.topic, label: "topic")
        try Self.validateNonEmpty(e.wing, label: "wing")
        try Self.validateNonEmpty(e.room, label: "room")
        try Self.validateNonEmpty(e.embeddingModelID, label: "embeddingModelID")
        _ = try await storage.rowStore.insert(
            table: "diary", values: Self.diaryValues(e))
    }

    private static func diaryValues(_ e: DiaryEntry) -> [String: TypedValue] {
        [
            "id": .text(e.id),
            "agentName": .text(e.agentName),
            "entry": .text(e.entry),
            "topic": .text(e.topic),
            "wing": .text(e.wing),
            "room": .text(e.room),
            "filedAt": .timestamp(e.filedAt),
            "embeddingModelID": .text(e.embeddingModelID),
            "tombstonedAt": e.tombstonedAt.map { TypedValue.timestamp($0) } ?? .null,
            "removedByBatch": e.removedByBatch.map { TypedValue.text($0) } ?? .null,
            "operationalBitmap": .bitmap(e.operationalBitmap),
            // Explicit reward channel (NEURONKIT_SPEC § 9 C-15).
            // REAL nullable: bind the f64 value or NULL.
            "reward": e.reward.map { TypedValue.float($0) } ?? .null,
            "rewardProvenance": e.rewardProvenance.map { TypedValue.text($0) } ?? .null
        ]
    }
}
