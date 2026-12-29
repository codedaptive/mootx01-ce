import Foundation
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogTests {
    @Test(arguments: [true, false])
    func relocateIgnoresATransientRecordOfTheSameName(_ hasRegisteredWork: Bool) throws {
        try withConfiguration { data in
            if hasRegisteredWork {
                let catalog = try catalogRegistering("work", in: data)
                let work = try #require(catalog.record(named: "work"))
                try EstateCatalog.writeManifest(sampleManifest("work"), to: work)
            } else {
                _ = try EstateCatalog.create()
            }

            let name = hasRegisteredWork ? "work" : "scratch7"
            let transient = EstateRecord(name: name,
                directory: data.appendingPathComponent("elsewhere/\(name)", isDirectory: true),
                kind: .transient)
            try EstateCatalog.writeManifest(sampleManifest(name), to: transient)
            let manifestBytes = try #require(bytes(at: transient.manifestURL))
            var catalog = try EstateCatalog.open(selecting: transient.directory.path)
            #expect(catalog.active.kind == .transient)
            #expect(catalog.active.name == name)
            let catalogBytes = try #require(bytes(at: EstateCatalog.catalogURL))
            let movedDirectory = data.appendingPathComponent("moved/\(name)", isDirectory: true)

            let error = try catalogError { try catalog.relocate(name: name, to: movedDirectory) }

            #expect(error == (hasRegisteredWork ? nil : .unknownName("scratch7")))
            #expect(bytes(at: transient.manifestURL) == manifestBytes)
            let loaded = try EstateCatalog.load()
            if hasRegisteredWork {
                #expect(catalog.active.kind == .transient)
                #expect(catalog.active.directory == transient.directory)
                let workRecords = loaded.records.filter { $0.name == "work" }
                #expect(workRecords.count == 1)
                #expect(workRecords.first?.directory == movedDirectory)
            } else {
                #expect(bytes(at: EstateCatalog.catalogURL) == catalogBytes)
                #expect(loaded.record(named: "scratch7") == nil)
            }
        }
    }
}
