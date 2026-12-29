// DbRefusalExitCodeTests+Fixtures.swift
//
// The fixed `now`, scratch catalog, stub key providers, stub failure and in-process
// runner shared by the db refusals exit-code suite's files.

#if os(macOS)
import ArgumentParser
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

/// A stub failure whose description is the text the create message quotes.
struct ExitCodeStubFailure: Error, CustomStringConvertible {
    let text: String
    var description: String { text }
}

extension DrainClosesEstateTests.DbRefusalExitCodeTests {
    static let now = Date(timeIntervalSince1970: 1_790_000_000)

    /// A scratch catalog whose only registered estate is `default`. Bare names
    /// resolve under the scratch `databases` folder, so nothing lands in the
    /// user's estate folder.
    struct Scratch {
        let root: URL
        let previousOverride: URL?
        var catalog: EstateCatalog

        init() throws {
            let root = FileManager.default.temporaryDirectory
                .appendingPathComponent("mootx01-db-refusal-exit-\(UUID().uuidString)", isDirectory: true)
            let previous = EstateCatalog.configurationDirectoryOverride
            // No tearDown runs when this initializer throws, so a failure here
            // restores the override and removes the scratch tree itself.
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

        /// Restore the previous configuration directory and remove the scratch tree.
        func tearDown() {
            EstateCatalog.configurationDirectoryOverride = previousOverride
            try? FileManager.default.removeItem(at: root)
        }

        /// The scratch catalog file, never the user's: guards every step that writes it.
        var catalogIsScratch: Bool { EstateCatalog.catalogURL.path.hasPrefix(root.path) }

        /// A folder under the scratch root, standardized the way a catalog record stores it.
        func directory(_ relative: String) -> URL {
            root.appendingPathComponent(relative, isDirectory: true).standardizedFileURL
        }
    }

    /// The key the provider hands `create`. Its origin is `.minted`, so a failed
    /// create takes the minted cleanup branch, which is the branch `run()` takes on
    /// the encrypted path with a key this create made.
    static func mintedKey(_ record: EstateRecord) -> (key: Data, origin: EstateOpenPosture.KeyOrigin) {
        (key: Data(repeating: 0x2A, count: 32), origin: EstateOpenPosture.KeyOrigin.minted)
    }

    /// A key the create did not mint (`.existing`), so a failed create takes the
    /// non-minted cleanup branch, which removes the directory without disposing a key.
    static func existingKey(_ record: EstateRecord) -> (key: Data, origin: EstateOpenPosture.KeyOrigin) {
        (key: Data(repeating: 0x2A, count: 32), origin: EstateOpenPosture.KeyOrigin.existing)
    }

    /// Disposes nothing and reports no failure: these tests never reach a Keychain.
    static func noDisposal(_ url: URL) -> [any Error] { [] }

    /// Parse `arguments` and run the command in this process, as `main` does, and
    /// return the error it throws. Nil when it succeeds.
    static func thrownByRun(_ arguments: [String]) async -> (any Error)? {
        do {
            var parsed = try Mootx01.parseAsRoot(arguments)
            if var asynchronous = parsed as? any AsyncParsableCommand {
                try await asynchronous.run()
            } else {
                try parsed.run()
            }
            return nil
        } catch {
            return error
        }
    }

    /// Writes a valid plaintext `estate.json` for `name` into `directory`. The
    /// `created` text is fixed so the bytes never depend on the clock, and a
    /// plaintext manifest needs no key, so no key is minted or read.
    static func writeValidPlaintextManifest(named name: String, in directory: URL) throws {
        try EstateCatalog.writeManifest(
            EstateManifest(name: name, schemaVersion: GeniusLocusKitSchema.version,
                           formatVersion: .current, encryption: .plaintext, created: "2026-11-01T00:00:00Z"),
            to: EstateRecord(name: name, directory: directory))
    }
}
#endif
