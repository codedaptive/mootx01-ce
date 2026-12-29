import Foundation
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogTests {
    @Test(arguments: [true, false])
    func renameIgnoresATransientRecordOfTheSameName(_ hasRegisteredWork: Bool) throws {
        try withConfiguration { data in
            let registeredDirectory = data.appendingPathComponent("databases/work", isDirectory: true)
            if hasRegisteredWork {
                let catalog = try catalogRegistering("work", in: data)
                let work = try #require(catalog.record(named: "work"))
                try EstateCatalog.writeManifest(sampleManifest("work"), to: work)
            } else {
                _ = try EstateCatalog.create()
            }

            let name = hasRegisteredWork ? "work" : "scratch7"
            let newName = hasRegisteredWork ? "office" : "other"
            let transient = EstateRecord(name: name,
                directory: data.appendingPathComponent("elsewhere/\(name)", isDirectory: true),
                kind: .transient)
            try EstateCatalog.writeManifest(sampleManifest(name), to: transient)
            let manifestBytes = try #require(bytes(at: transient.manifestURL))
            var catalog = try EstateCatalog.open(selecting: transient.directory.path)
            #expect(catalog.active.kind == .transient)
            #expect(catalog.active.name == name)

            let error = try catalogError { try catalog.rename(name, to: newName) }

            #expect(error == (hasRegisteredWork ? nil : .unknownName("scratch7")))
            #expect(bytes(at: transient.manifestURL) == manifestBytes)
            let loaded = try EstateCatalog.load()
            if hasRegisteredWork {
                let office = EstateRecord(name: "office", directory: registeredDirectory)
                let manifest = try? EstateCatalog.readManifest(of: office)
                #expect(manifest?.name == "office")
                #expect(loaded.record(named: "office")?.directory == registeredDirectory)
                #expect(loaded.record(named: "work") == nil)
            } else {
                #expect(loaded.record(named: "scratch7") == nil)
                #expect(loaded.record(named: "other") == nil)
            }
        }
    }

    @Test
    func renameToANameOnlyATransientCarriesSucceeds() throws {
        try withConfiguration { data in
            let registeredDirectory = data.appendingPathComponent("databases/lab", isDirectory: true)
            let initial = try catalogRegistering("lab", in: data)
            let lab = try #require(initial.record(named: "lab"))
            try EstateCatalog.writeManifest(sampleManifest("lab"), to: lab)
            let transient = EstateRecord(name: "work",
                directory: data.appendingPathComponent("elsewhere/work", isDirectory: true),
                kind: .transient)
            try EstateCatalog.writeManifest(sampleManifest("work"), to: transient)
            let manifestBytes = try #require(bytes(at: transient.manifestURL))
            var catalog = try EstateCatalog.open(selecting: transient.directory.path)
            #expect(catalog.active.kind == .transient)
            #expect(catalog.active.name == "work")

            let error = try catalogError { try catalog.rename("lab", to: "work") }

            #expect(error == nil)
            #expect(bytes(at: transient.manifestURL) == manifestBytes)
            let work = EstateRecord(name: "work", directory: registeredDirectory)
            let manifest = try? EstateCatalog.readManifest(of: work)
            #expect(manifest?.name == "work")
            let loaded = try EstateCatalog.load()
            #expect(loaded.record(named: "work")?.directory == registeredDirectory)
            #expect(loaded.record(named: "lab") == nil)
        }
    }
}
