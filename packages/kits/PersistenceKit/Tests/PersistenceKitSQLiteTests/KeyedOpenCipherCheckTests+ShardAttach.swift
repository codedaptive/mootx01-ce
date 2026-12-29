// KeyedOpenCipherCheckTests+ShardAttach.swift
// KeyedOpenCipherCheckTests: V4, the refused shard attach.

import Foundation
import Testing
import SQLCipher
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import EstateEncryption

extension KeyedOpenCipherCheckTests {

    // MARK: - V4 shard attach

    /// V4. `mergeShard` attaches a keyed shard, then checks the attached schema
    /// `shard`. Under cipher_status "0" the merge is refused, no estate row is
    /// written, and the shard is detached: a merge without the seam then succeeds.
    @Test func v4ShardAttachIsRefusedAndTheShardIsDetached() async throws {
        let dir = try PersistenceScratchDirectory.directory("v4-attach")
        let shardURL = dir.appendingPathComponent("estate.shard.sqlite")
        let estate = try SQLiteStorage(configuration: keyedConfiguration(dir.appendingPathComponent("estate.sqlite")))
        try await estate.open(schema: Self.schema)
        _ = try await estate.rowStore.insert(table: "items", values: ["id": .text("a"), "val": .text("estate")])

        let shard = try SQLiteShard(url: shardURL, configuration: estate.configuration)
        try shard.exec(Self.shardDDL)
        try shard.insert(table: "items", columns: ["id", "val"], rows: [[.text("b"), .text("shard")]])
        shard.close()

        let text = await backendErrorText("mergeShard (ATTACH of a keyed shard) under cipher_status \"0\"") {
            try await withCipherStatus("0") {
                try await estate.mergeShard(url: shardURL, copySQL: [Self.copyItems])
            }
        }
        #expect(text?.contains("cipher") == true,
                "the refusal must name the cipher check; got \(text ?? "no refusal")")
        #expect(text?.contains("shard") == true,
                "the refusal must name schema shard; got \(text ?? "no refusal")")
        if let text {
            #expect(!text.contains(Self.keyHex), "the refusal must not carry the key")
        }

        #expect(try await Self.rowCount(estate) == 1, "the refused merge writes no row")
        #expect(try await Self.value(estate, "a") == "estate", "the estate's own row is unchanged")
        #expect(try await Self.value(estate, "b") == nil, "the shard's row is not merged")

        try await estate.mergeShard(url: shardURL, copySQL: [Self.copyItems])
        #expect(try await Self.value(estate, "b") == "shard",
                "a merge after the refusal succeeds, so the refused merge detached the shard")
        await estate.close()
    }
}
