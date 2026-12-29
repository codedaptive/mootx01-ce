import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    public static func open() throws -> EstateCatalog {
        try refuseFlatLayout()
        return try FileManager.default.fileExists(atPath: catalogURL.path) ? load() : create()
    }

    public static func open(selecting value: String) throws -> EstateCatalog {
        try open().selecting(value)
    }

    public static func openFrozen() throws -> EstateCatalog {
        if FileManager.default.fileExists(atPath: catalogURL.path) {
            return try load()
        }
        return initialCatalog()
    }

    public static func openFrozen(selecting value: String) throws -> EstateCatalog {
        try openFrozen().selecting(value)
    }

    private func selecting(_ value: String) throws -> EstateCatalog {
        var catalog = self
        let selector = try EstateSelector(value)
        if let registered = try catalog.registeredRecord(selecting: value),
           let index = catalog.records.firstIndex(of: registered) {
            let record = catalog.records.remove(at: index)
            catalog.records.insert(record, at: 0)
            return catalog
        }
        guard let directory = selector.directory else {
            throw EstateCatalogError.unregisteredWithoutPath(value)
        }
        let transient = EstateRecord(name: selector.name, directory: directory, kind: .transient)
        // A zero-length estate.json is no declaration (`manifestIsEmpty`), as for the other catalog readers, so it
        // takes the no-manifest branch, whose `verifyFilesStayInside` still refuses linked files and directories.
        if FileManager.default.fileExists(atPath: transient.manifestURL.path), !Self.manifestIsEmpty(transient) {
            _ = try Self.readManifest(of: transient)
        } else {
            try Self.verifyFilesStayInside(transient)
        }
        catalog.records.insert(transient, at: 0)
        return catalog
    }
}
