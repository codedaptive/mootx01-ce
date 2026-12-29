import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

@Suite(.timeLimit(.minutes(1)), .persistenceScratchDirectory)
struct SQLiteKitIDValidationTests {


    @Test func sqliteKitIDRegistrationRejectsInvalidWithoutMutation() async throws {
        let url = PersistenceScratchDirectory.url("kit-id-fresh.sqlite")
        let storage = try makeStorage(url)
        let stream = storage.observer.observe(table: "kit_id_refused_probe", events: [.insert, .update, .delete])

        for kitID in Self.invalidKitIDs {
            for route in Route.allCases {
                let label = "\(route) with kit ID \(kitID.debugDescription)"
                let before = await snapshot(storage, url, kits: [kitID], tables: Self.refusedTables)
                await Self.expectConstraintViolation(label) {
                    try await route.run(storage, Self.acceptable(route, kitID: kitID))
                }
                let after = await snapshot(storage, url, kits: [kitID], tables: Self.refusedTables)
                let diff = Self.changes(before, after)
                #expect(diff.isEmpty, "\(label) changed state: \(diff)")
            }
        }

        try await storage.migrate(to: Self.probeLayout())
        try await expectSentinelFirst(storage, stream)
        await storage.close()
    }


    @Test func sqliteKitIDPopulatedRegistrationRefusalPreservesState() async throws {
        let url = PersistenceScratchDirectory.url("kit-id-populated.sqlite")
        let storage = try makeStorage(url)
        try await populate(storage)
        let stream = storage.observer.observe(table: "kit_id_refused_probe", events: [.insert, .update, .delete])

        for kitID in Self.invalidKitIDs {
            let kits = Self.populatedKits + [kitID]
            for route in Route.allCases {
                let label = "\(route) with kit ID \(kitID.debugDescription)"
                let before = await snapshot(storage, url, kits: kits, tables: Self.refusedTables)
                await Self.expectConstraintViolation(label) {
                    try await route.run(storage, Self.acceptable(route, kitID: kitID))
                }
                let after = await snapshot(storage, url, kits: kits, tables: Self.refusedTables)
                let diff = Self.changes(before, after)
                #expect(diff.isEmpty, "\(label) changed state: \(diff)")
            }
        }

        try await storage.migrate(to: Self.probeLayout())
        try await expectSentinelFirst(storage, stream)
        await storage.close()
    }


    @Test func sqliteKitIDRenameRejectsInvalidWithoutMutation() async throws {
        let freshURL = PersistenceScratchDirectory.url("kit-id-rename-fresh.sqlite")
        let fresh = try makeStorage(freshURL)
        let freshStream = fresh.observer.observe(table: "drawers", events: [.insert, .update, .delete])
        for kitID in Self.invalidKitIDs {
            await expectRenamesRefused(fresh, freshURL, pairs: [(kitID, "NewKit"), ("OldKit", kitID), (kitID, kitID)])
        }
        try await fresh.open(schema: Self.baseLayout("OldKit"))
        try await expectSentinelFirst(fresh, freshStream, table: "drawers", extraValues: ["name": .text("fresh sentinel")])
        await fresh.close()

        let url = PersistenceScratchDirectory.url("kit-id-rename-populated.sqlite")
        let storage = try makeStorage(url)
        try await populate(storage)
        let stream = storage.observer.observe(table: "drawers", events: [.insert, .update, .delete])
        for kitID in Self.invalidKitIDs {
            await expectRenamesRefused(storage, url, pairs: [
                (kitID, "FreshNew"), ("OldKit", kitID), (kitID, kitID), (kitID, "NewKit"), ("NoSuchKit", kitID),
            ])
        }
        try await expectSentinelFirst(storage, stream, table: "drawers", extraValues: ["name": .text("populated sentinel")])
        await storage.close()
    }

    @Test func sqliteKitIDInvalidRenamePreservesOwnership() async throws {
        for kitID in Self.invalidKitIDs {
            let url = PersistenceScratchDirectory.url("kit-id-owner.sqlite")
            let storage = try makeStorage(url)
            try await storage.migrate(to: Self.baseLayout("OldKit"))
            let stream = storage.observer.observe(table: "drawers", events: [.insert, .update, .delete])
            let kits = ["OldKit", kitID]
            let before = await snapshot(storage, url, kits: kits, tables: ["drawers"])
            let label = "rename OldKit to \(kitID.debugDescription)"
            await Self.expectConstraintViolation(label) {
                _ = try await storage.renameSchemaKit(from: "OldKit", to: kitID)
            }
            let after = await snapshot(storage, url, kits: kits, tables: ["drawers"])
            let diff = Self.changes(before, after)
            #expect(diff.isEmpty, "\(label) changed state: \(diff)")
            try await expectSentinelFirst(storage, stream, table: "drawers", extraValues: ["name": .text("ownership sentinel")])

            await Self.expectAccepted("OldKit migrates drawers after \(label)") {
                try await migrateSchema(of: storage, to: Self.changedLayout("OldKit"), admission: mintSchemaUpgradeAdmission())
            }
            #expect(try await storage.currentSchemaVersion(for: "OldKit") == 2)
            await storage.close()
        }
    }
}
