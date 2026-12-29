// CrossSpellingIDBindingTests+MemoryMutations.swift: update, confirm, withdraw, erase and move find a drawer stored in the other port's spelling.

import Testing
import Foundation
import GeniusLocusKit
@testable import LocusKit // @testable: Estate.store, DrawerStore.addDrawer and Estate.addTunnel are internal
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension CrossSpellingIDBindingTests {

    // MARK: - Memory mutations find a Rust-spelled drawer

    @Test func updateMemoryResolvesADrawerStoredInTheOtherPortsSpelling() async throws {
        let h = try await makeHarness("update")
        let stored = try await plantRustSpelled(Self.idA, content: "xspell update target", in: h)
        #expect(try await storedDrawer(stored, in: h).adjectiveSensitivity == .normal)

        let result = try await call("moot_update_memory", [
            "memory_id": .string(Self.idA.uuidString),
            "mutation": .string("correct_sensitivity"),
            "sensitivity": .string("elevated"),
        ], in: h)

        #expect(!isError(result), "update must find the lowercase-stored drawer; got: \(result)")
        #expect(data(result)?.isEmpty == true, "the wire must not echo the caller's id")
        #expect(try await storedDrawer(stored, in: h).adjectiveSensitivity == .elevated,
                "the stored row must carry the corrected sensitivity")
    }

    @Test func confirmMemoryResolvesADrawerStoredInTheOtherPortsSpelling() async throws {
        let h = try await makeHarness("confirm")
        let stored = try await plantRustSpelled(Self.idA, content: "xspell confirm target", in: h)
        #expect(try await storedDrawer(stored, in: h).confirmation != .userConfirmed)

        let result = try await call("moot_confirm_memory", [
            "memory_id": .string(Self.idA.uuidString),
        ], in: h)

        #expect(!isError(result), "confirm must find the lowercase-stored drawer; got: \(result)")
        #expect(try await storedDrawer(stored, in: h).confirmation == .userConfirmed,
                "the stored row must be user-confirmed")
    }

    @Test func withdrawMemoryResolvesADrawerStoredInTheOtherPortsSpelling() async throws {
        let h = try await makeHarness("withdraw")
        let stored = try await plantRustSpelled(Self.idA, content: "xspell withdraw target", in: h)
        #expect(try await storedDrawer(stored, in: h).state == .active)

        let result = try await call("moot_withdraw_memory", [
            "memory_id": .string(Self.idA.uuidString),
            "reason": .string("cross-spelling withdraw"),
        ], in: h)

        #expect(!isError(result), "withdraw must find the lowercase-stored drawer; got: \(result)")
        #expect(try await storedDrawer(stored, in: h).state == .withdrawn,
                "the stored row must be withdrawn")
    }

    @Test func eraseMemoryResolvesADrawerStoredInTheOtherPortsSpelling() async throws {
        let h = try await makeHarness("erase")
        let stored = try await plantRustSpelled(Self.idA, content: "xspell erase target", in: h)

        let result = try await call("moot_erase_memory", [
            "memory_id": .string(Self.idA.uuidString),
            "confirmation": .bool(true),
            "reason": .string("cross-spelling erase"),
        ], in: h)

        #expect(!isError(result), "erase must find the lowercase-stored drawer; got: \(result)")
        let meta = result.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue
        #expect(meta?["tombstonedCount"]?.integerValue == 1, "exactly the planted row is tombstoned; got: \(result)")
        let row = try #require(try await rawDrawerRows(stored, in: h).first, "the tombstoned row keeps its stored id")
        #expect(row["tombstonedAt"] != nil && row["tombstonedAt"] != .null,
                "the stored row must carry a tombstone")
    }

    @Test func moveMemoryResolvesADrawerStoredInTheOtherPortsSpelling() async throws {
        let h = try await makeHarness("move")
        let stored = try await plantRustSpelled(Self.idA, content: "xspell move target", in: h)
        let before = try await storedDrawer(stored, in: h).parentNodeId

        let result = try await call("moot_move_memory", [
            "memory_id": .string(Self.idA.uuidString),
            "wing": .string("xspell-moved"),
            "room": .string("moved-room"),
        ], in: h)

        #expect(!isError(result), "move must find the lowercase-stored drawer; got: \(result)")
        #expect(try await storedDrawer(stored, in: h).parentNodeId != before,
                "the stored row must sit under a new parent node")
    }
}
