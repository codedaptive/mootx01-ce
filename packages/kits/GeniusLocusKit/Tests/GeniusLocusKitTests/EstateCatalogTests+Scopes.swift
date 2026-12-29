// EstateCatalogTests+Scopes.swift
// EstateCatalogTests: creating the default record, the platform directory, scoped configuration directories and open (suite declared in EstateCatalogTests.swift).

import Foundation
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogTests {
    @Test func createWritesTheDefaultRecordAndIsIdempotent() throws {
        try withConfiguration { data in
            let catalog = try EstateCatalog.create()
            #expect(catalog.records.count == 1)
            #expect(catalog.active.name == "default")
            #expect(catalog.defaultLocation == data.appendingPathComponent("databases", isDirectory: true).standardizedFileURL)
            #expect(catalog.active.directory == catalog.directory(forBareName: "default"))
            #expect(try file(data).defaultLocation == data.standardizedFileURL.path + "/databases")
            #expect(try fileEntries(data) == [.init(name: "default", path: data.standardizedFileURL.path + "/databases/default")])
            var again = try EstateCatalog.create()
            #expect(again == catalog)
            try again.register(name: "extra", directory: data.appendingPathComponent("databases/extra"))
            #expect(try EstateCatalog.create().records.count == 2)   // did not overwrite
        }
    }

    @Test func platformDirectoryIsApplicationSupportPlusProductIdentifier() {
        // The test process is unsandboxed, so the family home is the user's home.
        let expected = MootProductIdentity.Storage.processHome()
            .appendingPathComponent("Library/Application Support/\(EstateCatalog.productIdentifier)", isDirectory: true)
            .standardizedFileURL
        #expect(expected == URL(fileURLWithPath: NSHomeDirectory(), isDirectory: true)
            .appendingPathComponent("Library/Application Support/\(EstateCatalog.productIdentifier)", isDirectory: true)
            .standardizedFileURL)
        #expect(EstateCatalog.configurationDirectory == expected)
        #expect(EstateCatalog.catalogURL.lastPathComponent == "estatecatalog.json")
        #expect(EstateCatalog.initialDefaultLocation == expected.appendingPathComponent("databases", isDirectory: true).standardizedFileURL)
        #expect(EstateCatalog.productIdentifier == MootProductIdentity.Storage.applicationSupportFolder)
    }

    /// Two tasks each scope the configuration directory to their own scratch
    /// directory. The rendezvous holds both until both are inside their scope,
    /// and again until both have created their catalog, so a shared override
    /// would hand one task the other's directory.
    @Test func concurrentScopesEachSeeOnlyTheirOwnDirectory() async throws {
        let first = try scratch()
        let second = try scratch()
        defer {
            try? FileManager.default.removeItem(at: first)
            try? FileManager.default.removeItem(at: second)
        }
        let rendezvous = Rendezvous(parties: 2)
        @Sendable func observe(_ data: URL) async throws -> (seen: URL, location: URL) {
            try await EstateCatalog.$scopedConfigurationDirectory.withValue(data) {
                await rendezvous.arrive()
                let seen = EstateCatalog.configurationDirectory
                let location = try EstateCatalog.create().defaultLocation
                await rendezvous.arrive()
                return (seen, location)
            }
        }
        async let a = observe(first)
        async let b = observe(second)
        let (seenA, seenB) = try await (a, b)
        #expect(seenA.seen == first)
        #expect(seenB.seen == second)
        #expect(seenA.location == first.appendingPathComponent("databases", isDirectory: true).standardizedFileURL)
        #expect(seenB.location == second.appendingPathComponent("databases", isDirectory: true).standardizedFileURL)
        #expect(FileManager.default.fileExists(atPath: first.appendingPathComponent(EstateCatalog.fileName).path))
        #expect(FileManager.default.fileExists(atPath: second.appendingPathComponent(EstateCatalog.fileName).path))
    }

    /// A scope is the task's alone: a nested scope wins over the outer one and
    /// restores it on return, a detached task, which inherits no task-local
    /// values, reads the platform directory, and nothing outlives the scope.
    /// The process-wide override is not set here: this suite runs in parallel,
    /// and setting it would reach the tests that read the platform directory.
    @Test func aScopeNestsAndEndsWithItsTask() async throws {
        let outer = try scratch()
        let inner = try scratch()
        defer {
            try? FileManager.default.removeItem(at: outer)
            try? FileManager.default.removeItem(at: inner)
        }
        try await EstateCatalog.$scopedConfigurationDirectory.withValue(outer) {
            #expect(EstateCatalog.configurationDirectory == outer)
            EstateCatalog.$scopedConfigurationDirectory.withValue(inner) {
                #expect(EstateCatalog.configurationDirectory == inner)
            }
            #expect(EstateCatalog.configurationDirectory == outer)
            let detached = await Task.detached { EstateCatalog.configurationDirectory }.value
            #expect(detached == MootProductIdentity.Storage.configurationDirectory)
            _ = try EstateCatalog.create()
        }
        #expect(EstateCatalog.scopedConfigurationDirectory == nil)
        #expect(FileManager.default.fileExists(atPath: outer.appendingPathComponent(EstateCatalog.fileName).path))
    }

    @Test(arguments: [false, true])
    func openRefusesFlatLayoutWithoutWriting(catalogPresent: Bool) throws {
        try withConfiguration { data in
            if catalogPresent { _ = try EstateCatalog.create() }
            let flat = data.appendingPathComponent("estate.sqlite")
            try Data("flat".utf8).write(to: flat)
            let before = try listing(data)
            let error = try #require(throws: EstateCatalogError.self) { try EstateCatalog.open() }
            #expect(error == .migrationRequired(flat: flat))
            #expect(error.description.contains("mootx01 upgrade"))
            #expect(try listing(data) == before)
            #expect(try Data(contentsOf: flat) == Data("flat".utf8))
            #expect(!FileManager.default.fileExists(atPath: data.appendingPathComponent("databases").path))
            if !catalogPresent { #expect(!FileManager.default.fileExists(atPath: EstateCatalog.catalogURL.path)) }
        }
    }

    @Test func openCreatesWhenAbsentAndLoadsWhenPresent() throws {
        try withConfiguration { data in
            #expect(EstateCatalog.configurationDirectory == data)
            #expect(EstateCatalog.catalogURL == data.appendingPathComponent("estatecatalog.json"))
            #expect(!FileManager.default.fileExists(atPath: EstateCatalog.catalogURL.path))
            let first = try EstateCatalog.open()
            #expect(first.active.name == "default")
            #expect(try EstateCatalog.open() == first)
        }
    }
}

/// Suspends each arriving task until `parties` tasks have arrived, then
/// releases them all and resets for the next round.
private actor Rendezvous {
    private let parties: Int
    private var waiting: [CheckedContinuation<Void, Never>] = []

    init(parties: Int) { self.parties = parties }

    func arrive() async {
        if waiting.count + 1 == parties {
            let released = waiting
            waiting = []
            released.forEach { $0.resume() }
            return
        }
        await withCheckedContinuation { waiting.append($0) }
    }
}
