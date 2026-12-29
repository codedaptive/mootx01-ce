import Foundation
import Testing
@testable import GeniusLocusKit

extension EstateCatalogTests {
    @Test
    func activateRefusesANameOnlyATransientCarries() throws {
        try withConfiguration { data in
            _ = try EstateCatalog.create()
            let transient = EstateRecord(name: "scratch7",
                directory: data.appendingPathComponent("elsewhere/scratch7", isDirectory: true),
                kind: .transient)
            try EstateCatalog.writeManifest(sampleManifest("scratch7"), to: transient)
            var catalog = try EstateCatalog.open(selecting: transient.directory.path)
            #expect(catalog.active.kind == .transient)
            let before = try #require(bytes(at: EstateCatalog.catalogURL))

            let error = try catalogError { try catalog.activate(name: "scratch7") }

            #expect(error == .unknownName("scratch7"))
            #expect(bytes(at: EstateCatalog.catalogURL) == before)
        }
    }

    @Test
    func registerAcceptsANameOnlyATransientCarries() throws {
        try withConfiguration { data in
            _ = try EstateCatalog.create()
            let transient = EstateRecord(name: "scratch7",
                directory: data.appendingPathComponent("elsewhere/scratch7", isDirectory: true),
                kind: .transient)
            try EstateCatalog.writeManifest(sampleManifest("scratch7"), to: transient)
            var catalog = try EstateCatalog.open(selecting: transient.directory.path)
            #expect(catalog.active.kind == .transient)
            let directory = data.appendingPathComponent("databases/scratch7", isDirectory: true)

            let error = try catalogError { try catalog.register(name: "scratch7", directory: directory) }

            #expect(error == nil)
            let loaded = try EstateCatalog.load()
            let record = loaded.records.first { $0.name == "scratch7" }
            #expect(record?.kind == .registered)
            #expect(record?.directory == directory)
        }
    }

    @Test
    func removeOfARegisteredNameShadowedByATransientSucceeds() throws {
        try withConfiguration { data in
            _ = try catalogRegistering("work", in: data)
            let transient = EstateRecord(name: "work",
                directory: data.appendingPathComponent("elsewhere/work", isDirectory: true),
                kind: .transient)
            try EstateCatalog.writeManifest(sampleManifest("work"), to: transient)
            var catalog = try EstateCatalog.open(selecting: transient.directory.path)
            #expect(catalog.active.kind == .transient)

            let error = try catalogError { try catalog.remove(name: "work") }

            #expect(error == nil)
            #expect(catalog.active.name == "work")
            #expect(catalog.active.kind == .transient)
            #expect(catalog.active.directory == transient.directory)
            let loaded = try EstateCatalog.load()
            #expect(loaded.records.first { $0.name == "work" } == nil)
        }
    }

    @Test(arguments: [false, true])
    func registeredRecordSelectingIgnoresATransient(_ hasRegisteredWork: Bool) throws {
        try withConfiguration { data in
            if hasRegisteredWork {
                _ = try catalogRegistering("work", in: data)
            } else {
                _ = try EstateCatalog.create()
            }
            let name = hasRegisteredWork ? "work" : "scratch7"
            let transient = EstateRecord(name: name,
                directory: data.appendingPathComponent("elsewhere/\(name)", isDirectory: true),
                kind: .transient)
            try EstateCatalog.writeManifest(sampleManifest(name), to: transient)
            let catalog = try EstateCatalog.open(selecting: transient.directory.path)
            #expect(catalog.active.kind == .transient)

            let record = try catalog.registeredRecord(selecting: name)

            if hasRegisteredWork {
                #expect(record?.kind == .registered)
                #expect(record?.directory == data.appendingPathComponent("databases/work", isDirectory: true))
            } else {
                #expect(record == nil)
            }
        }
    }

    /// `default` is always registered first, so a registered `work` is at 1,
    /// or at 2 behind a transient at the head.
    @Test(arguments: [
        (name: "work", registered: true, transient: false, expected: 1),
        (name: "work", registered: false, transient: true, expected: nil),
        (name: "work", registered: true, transient: true, expected: 2),
        (name: "absent", registered: true, transient: true, expected: nil),
    ] as [(name: String, registered: Bool, transient: Bool, expected: Int?)])
    func registeredPositionFindsOnlyRegisteredRecords(
        _ row: (name: String, registered: Bool, transient: Bool, expected: Int?)
    ) throws {
        try withConfiguration { data in
            var catalog = try row.registered ? catalogRegistering("work", in: data) : EstateCatalog.create()
            if row.transient {
                let transient = EstateRecord(name: "work",
                    directory: data.appendingPathComponent("elsewhere/work", isDirectory: true),
                    kind: .transient)
                try EstateCatalog.writeManifest(sampleManifest("work"), to: transient)
                catalog = try EstateCatalog.open(selecting: transient.directory.path)
                #expect(catalog.active.kind == .transient)
            }

            #expect(catalog.registeredPosition(named: row.name) == row.expected)
        }
    }
}
