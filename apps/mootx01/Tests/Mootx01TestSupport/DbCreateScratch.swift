#if os(macOS)
import Foundation
@_spi(Testing) import GeniusLocusKit

public struct DbCreateScratch {
    public let root: URL
    public let previousOverride: URL?
    public var catalog: EstateCatalog

    public init() throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("mootx01-db-create-order-\(UUID().uuidString)", isDirectory: true)
        let previous = EstateCatalog.configurationDirectoryOverride
        do {
            let configuration = root.appendingPathComponent("config", isDirectory: true)
            try FileManager.default.createDirectory(at: configuration, withIntermediateDirectories: true)
            EstateCatalog.configurationDirectoryOverride = configuration
            catalog = try EstateCatalog.create()
            self.root = root
            previousOverride = previous
        } catch {
            EstateCatalog.configurationDirectoryOverride = previous
            try? FileManager.default.removeItem(at: root)
            throw error
        }
    }

    public func tearDown() {
        EstateCatalog.configurationDirectoryOverride = previousOverride
        try? FileManager.default.removeItem(at: root)
    }

    public var catalogIsScratch: Bool { EstateCatalog.catalogURL.path.hasPrefix(root.path) }

    public func record(for name: String) -> EstateRecord {
        EstateRecord(name: name, directory: catalog.directory(forBareName: name))
    }

    public func directory(_ relative: String) -> URL {
        root.appendingPathComponent(relative, isDirectory: true).standardizedFileURL
    }
}
#endif
