import Foundation
import Testing
@testable import GeniusLocusKit

extension EstateCatalogTests {
    /// Checking removal has the same refusals as removal and changes nothing.
    @Test(arguments: [
        (registered: false, transient: nil, name: "absent", expected: .unknownName("absent")),
        (registered: false, transient: nil, name: "default", expected: .cannotRemoveActive("default")),
        (registered: true, transient: nil, name: "default", expected: .cannotRemoveActive("default")),
        (registered: false, transient: "default", name: "default", expected: .cannotRemoveLastRegistered("default")),
        (registered: false, transient: "scratch7", name: "default", expected: .cannotRemoveLastRegistered("default")),
        (registered: true, transient: nil, name: "work", expected: nil),
    ] as [(registered: Bool, transient: String?, name: String, expected: EstateCatalogError?)])
    func checkRemoveRefusesExactlyAsRemove(
        _ row: (registered: Bool, transient: String?, name: String, expected: EstateCatalogError?)
    ) throws {
        try withConfiguration { data in
            var catalog = try row.registered ? catalogRegistering("work", in: data) : EstateCatalog.create()
            if let name = row.transient {
                let transient = EstateRecord(name: name,
                    directory: data.appendingPathComponent("elsewhere/\(name)", isDirectory: true),
                    kind: .transient)
                try EstateCatalog.writeManifest(sampleManifest(name), to: transient)
                catalog = try EstateCatalog.open(selecting: transient.directory.path)
                #expect(catalog.active.kind == .transient)
            }
            let before = try #require(bytes(at: EstateCatalog.catalogURL))
            let inode = try #require(fileNumber(at: EstateCatalog.catalogURL))
            let records = catalog.records

            let checked = try catalogError { try catalog.checkRemove(name: row.name) }

            #expect(checked == row.expected)
            #expect(bytes(at: EstateCatalog.catalogURL) == before)
            #expect(fileNumber(at: EstateCatalog.catalogURL) == inode)
            #expect(catalog.records == records)
            if row.expected == .cannotRemoveLastRegistered("default") {
                #expect(checked?.description == "cannot remove 'default': it is the only registered estate")
            }
            if row.expected != nil {
                let removed = try catalogError { try catalog.remove(name: row.name) }
                #expect(removed == row.expected)
                #expect(bytes(at: EstateCatalog.catalogURL) == before)
                #expect(fileNumber(at: EstateCatalog.catalogURL) == inode)
                #expect(catalog.records == records)
            }
        }
    }
}
