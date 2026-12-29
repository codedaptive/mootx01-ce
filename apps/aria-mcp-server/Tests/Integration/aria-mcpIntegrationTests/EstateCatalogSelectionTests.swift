import Testing
import Foundation
@_spi(Testing) import GeniusLocusKit
@testable import aria_mcp

@Suite("aria-mcp estate catalog selection")
struct EstateCatalogSelectionTests {
    private func withScratchCatalog<T>(_ body: (URL) throws -> T) throws -> T {
        let tmp = FileManager.default.temporaryDirectory
            .appendingPathComponent("aria-mcp-sel-\(ProcessInfo.processInfo.processIdentifier)-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tmp) }
        return try EstateCatalog.$scopedConfigurationDirectory.withValue(tmp) {
            try body(tmp)
        }
    }

    @Test func registeredRecordWithoutInMemoryIsRegistered() throws {
        try withScratchCatalog { _ in
            let catalog = try EstateCatalog.create()
            let record = catalog.active
            #expect(record.kind == .registered)
            #expect(AriaMCPMain.isRegisteredOpening(kind: record.kind, inMemory: false))
        }
    }

    @Test func transientRecordIsAlwaysTransient() throws {
        try withScratchCatalog { tmp in
            _ = try EstateCatalog.create()
            let transientDir = tmp.appendingPathComponent("scratch", isDirectory: true)
            try FileManager.default.createDirectory(at: transientDir, withIntermediateDirectories: true)
            let selector = "\(transientDir.path)/bench"
            let catalog = try EstateCatalog.open(selecting: selector)
            let record = catalog.active
            #expect(record.kind == .transient)
            #expect(!AriaMCPMain.isRegisteredOpening(kind: record.kind, inMemory: false))
            #expect(!AriaMCPMain.isRegisteredOpening(kind: record.kind, inMemory: true))
        }
    }
}
