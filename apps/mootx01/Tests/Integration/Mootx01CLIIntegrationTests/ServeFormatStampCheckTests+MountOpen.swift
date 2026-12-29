// ServeFormatStampCheckTests+MountOpen.swift
//
// ServeFormatStampCheckTests: `ServeMounts.open` on a stale, a new and a current estate
// (T4 to T6).

#if os(macOS)
import Foundation
import SQLite3
import Testing
@_spi(Testing) import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootEstateOpen
@testable import MootInstallerCore
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

extension ServeFormatStampCheckTests {

    // MARK: mount open (T4 to T6)

    // slow (5.1 s to 5.6 s measured): one estate is provisioned through GeniusLocusKit, which is the
    // bulk of the time; `ServeMounts.open` then refuses it at once.
    @Test("ServeMounts.open refuses an estate stamped older than the runtime: the thrown description names the estate and the chain, and the bytes stay")
    func mountOpenRefusesAnOlderStampWithItsDescription() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let record = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("mount-older", isDirectory: true), name: "mount-older")
        try FormatStampFixture.restamp(record, to: FormatStampFixture.olderVersion)
        let before = try FormatStampSnapshot(record)
        let expected = FormatStampText.mountDescription(record, chain: FormatStampText.upgradeRequired)

        do {
            _ = try await ServeMounts.open(
                try ServeMounts.prepare(.init(record: record, recorded: false, flagged: true)), kit: GeniusLocusKit(), owner: FormatStampFixture.owner(),
                residency: FormatStampFixture.residency(), port: FormatStampFixture.port, now: testNow)
            Issue.record("ServeMounts.open opened an estate stamped older than the runtime")
        } catch {
            let described = String(describing: error)
            #expect(described == expected, "the thrown description must be \(expected); it was \(described)")
        }
        try FormatStampExpect.untouched(record, before: before)
    }

    // slow: end-to-end product validation (live estate, FDC build)
    @Test("ServeMounts.open of a new transient estate is a first run: created, stamped current, manifest written, default encoder provisioned")
    func mountOpenOfANewEstateIsAFirstRun() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let directory = scratch.estates.appendingPathComponent("fresh", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let record = EstateRecord(name: "fresh", directory: directory, kind: .transient)
        // The fixture: the database file does not exist yet, so this is a new estate.
        #expect(!FileManager.default.fileExists(atPath: record.databaseURL.path),
                "fixture: the database file is absent before the open")

        let kit = GeniusLocusKit()
        let mount = try await FormatStampFixture.withSubjectRiderOff {
            try await ServeMounts.open(
                try ServeMounts.prepare(.init(record: record, recorded: false, flagged: true)), kit: kit, owner: FormatStampFixture.owner(),
                residency: FormatStampFixture.residency(), port: FormatStampFixture.port, now: testNow)
        }
        try await kit.close(mount.handle)

        #expect(FileManager.default.fileExists(atPath: record.databaseURL.path),
                "a new estate's database file exists after the open")
        let stamp = try await FormatStampFixture.formatStamp(of: record)
        #expect(stamp == .current, "a new estate is stamped at the current format")
        let manifest = try EstateCatalog.readManifest(of: record)
        // GLK records encryption off for a transient record whose declaration is not encrypted (GENIUSLOCUSKIT_SPEC, refreshEncryption).
        #expect(manifest.formatVersion == .current && manifest.encryption == .off,
                "a new transient estate's estate.json records the current format and encryption off")
        // openAndWire provisions the default encoder on a first run only. The key lives
        // in the estate's manifest table, which is raw SQLite here because the kit's
        // reader is package-scoped.
        let provider = try FormatStampFixture.rawValue(
            record, "SELECT value FROM manifest WHERE key = 'embedding_provider'")
        #expect(provider == "encoder",
                "the first run provisions the default encoder; a new mount that is not a first run leaves it unset")
    }

    // This existing-estate reopen checks the stamp, opens the estate and wires the substores.
    // It does not run GLKMigrationCatalog.prepare.
    // slow: end-to-end product validation (live estate, FDC build). One estate is provisioned (GeniusLocusKit's provision is the bulk of the time).
    @Test("ServeMounts.open of a current-stamped estate opens it without converting or rewriting its manifest")
    func mountOpenOfACurrentEstateLeavesItsManifestAlone() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let record = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("current", isDirectory: true), name: "current")
        // The fixture: estate.json is absent before the open, so only a manifest refresh
        // could create it.
        if FileManager.default.fileExists(atPath: record.manifestURL.path) {
            try FileManager.default.removeItem(at: record.manifestURL)
        }
        #expect(!FileManager.default.fileExists(atPath: record.manifestURL.path),
                "fixture: estate.json is absent before the open")

        let kit = GeniusLocusKit()
        let mount = try await FormatStampFixture.withSubjectRiderOff {
            try await ServeMounts.open(
                try ServeMounts.prepare(.init(record: record, recorded: false, flagged: true)), kit: kit, owner: FormatStampFixture.owner(),
                residency: FormatStampFixture.residency(), port: FormatStampFixture.port, now: testNow)
        }
        try await kit.close(mount.handle)

        #expect(!FileManager.default.fileExists(atPath: record.manifestURL.path),
                "the open wrote estate.json; an open of an existing estate must not convert or rewrite the manifest")
        let stamp = try await FormatStampFixture.formatStamp(of: record)
        #expect(stamp == .current, "the stamp stays at the current format")
    }
}

#endif
