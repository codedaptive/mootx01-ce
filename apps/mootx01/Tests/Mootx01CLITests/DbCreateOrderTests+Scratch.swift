#if os(macOS)
import ArgumentParser
import Darwin
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01
import Mootx01TestSupport

extension DrainClosesEstateTests.DbCreateOrderTests {
    static func blockCatalogWrite(_ scratch: DbCreateScratch) throws {
        try #require(scratch.catalogIsScratch, "the catalog must be the scratch one before it is replaced")
        try FileManager.default.removeItem(at: EstateCatalog.catalogURL)
        try FileManager.default.createDirectory(at: EstateCatalog.catalogURL, withIntermediateDirectories: false)
    }

    static func createCaseVariantAsSeparateEstate(_ scratch: inout DbCreateScratch) throws {
        let estate = scratch.directory("estates/gate")
        try scratch.catalog.register(name: "gate", directory: estate)
        let upper = scratch.directory("estates/GATE")
        let recorder = KeyRecorder()

        let created = try DbCreateCommand.performCreate(
            value: upper.path, noEncrypt: true, now: Self.now,
            provideKey: recorder.provide, disposeKey: recorder.dispose,
            catalog: &scratch.catalog)

        #expect(!created.registered, "a different letter case is a different, unregistered path")
        #expect(created.record.directory.path == upper.path)
        #expect(FileManager.default.fileExists(atPath: upper.path), "the separate directory is created")
        #expect(try EstateCatalog.readManifest(of: created.record).encryption == .plaintext)
        #expect(recorder.provisionCalls.isEmpty, "the plaintext path asks for no key")
        #expect(scratch.catalog.record(named: "gate")?.directory == estate, "the registered estate is unchanged")
    }
}
#endif
