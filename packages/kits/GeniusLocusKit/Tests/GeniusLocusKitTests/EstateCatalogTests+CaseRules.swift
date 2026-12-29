// EstateCatalogTests+CaseRules.swift
// EstateCatalogTests: case and identity rules for absent, linked and Unicode selector directories (suite declared in EstateCatalogTests.swift).

import Foundation
import MootProductIdentity
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit

extension EstateCatalogTests {
    /// S-139 item 1: a registered estate whose DIRECTORY is absent, named
    /// through a symbolic link to its existing parent, selects its registered
    /// record: the longest existing prefix is resolved and the absent tail
    /// appended. An unregistered sibling still attaches a transient. The
    /// selection creates nothing.
    @Test func registeredAbsentDirectoryThroughALinkedParentSelectsTheRegisteredRecord() throws {
        try withConfiguration { data in
            let real = try registeredAbsentEstate(in: data)
            let link = data.appendingPathComponent("linked-volume")
            try FileManager.default.createSymbolicLink(at: link, withDestinationURL: real)
            let value = link.path + "/Estates/Work"
            let selected = try EstateCatalog.open(selecting: value)
            #expect(selected.active.kind == .registered, "\(value): \(selected.active)")
            #expect(selected.records.map(\.name) == ["work", "default"], "\(value)")
            #expect(try EstateCatalog.open().registeredRecord(selecting: value)?.name == "work")
            let other = try EstateCatalog.open(selecting: real.path + "/Estates/Other")
            #expect(other.active.kind == .transient)
            #expect(!FileManager.default.fileExists(atPath: real.appendingPathComponent("Estates").path))
        }
    }

    /// A case variant of a registered estate's absent directory selects the
    /// registered record where the scratch volume looks names up
    /// case-insensitively (macOS APFS by default), and attaches a transient
    /// where it does not. The test asks the volume itself, independently of the
    /// code under test: whether a case variant of an existing directory exists.
    /// A tail that differs by more than case is never the registered record.
    @Test func caseVariantOfAnAbsentDirectoryFollowsTheVolumeCaseRule() throws {
        try withConfiguration { data in
            let real = try registeredAbsentEstate(in: data)
            let insensitive = FileManager.default.fileExists(atPath: data.path + "/VOLUMES/big")
            for value in [real.path + "/estates/WORK", data.path + "/VOLUMES/big/ESTATES/work"] {
                let selected = try EstateCatalog.open(selecting: value)
                if insensitive {
                    #expect(selected.active.kind == .registered, "\(value): \(selected.active)")
                    #expect(selected.records.map(\.name) == ["work", "default"], "\(value)")
                } else {
                    #expect(selected.active.kind == .transient, "\(value): \(selected.active)")
                }
            }
            let longer = try EstateCatalog.open(selecting: real.path + "/Estates/Work2")
            #expect(longer.active.kind == .transient)
            #expect(!FileManager.default.fileExists(atPath: real.appendingPathComponent("Estates").path))
        }
    }

    /// The case fold covers ASCII letters only: a variant that also differs in
    /// the case of a non-ASCII letter (`café` / `CAFÉ`) is another name to the
    /// comparison on every volume, and attaches a transient. And a dangling
    /// symbolic link where the absent tail begins leads to a directory whose
    /// case rule the prefix's directory does not tell, so the tail behind it
    /// compares exactly: the registered spelling selects, a case variant does
    /// not. Both hold on a case-insensitive scratch volume, where the fold
    /// would otherwise match.
    @Test func theCaseFoldIsASCIIOnlyAndStopsAtADanglingLink() throws {
        try withConfiguration { data in
            let real = try registeredAbsentEstate(in: data)
            let link = real.appendingPathComponent("lnk")
            try FileManager.default.createSymbolicLink(
                at: link, withDestinationURL: data.appendingPathComponent("nowhere/missing"))
            var registering = try EstateCatalog.open()
            try registering.register(name: "cafe", directory: real.appendingPathComponent("Estates/caf\u{E9}", isDirectory: true))
            try registering.register(name: "linked", directory: link.appendingPathComponent("Work", isDirectory: true))
            let catalog = try EstateCatalog.open()
            #expect(try catalog.registeredRecord(selecting: real.path + "/Estates/caf\u{E9}")?.name == "cafe")
            let nonASCII = real.path + "/Estates/CAF\u{C9}"
            #expect(try catalog.registeredRecord(selecting: nonASCII) == nil)
            #expect(try EstateCatalog.open(selecting: nonASCII).active.kind == .transient)
            #expect(try catalog.registeredRecord(selecting: real.path + "/lnk/Work")?.name == "linked")
            let behindLink = real.path + "/lnk/WORK"
            #expect(try catalog.registeredRecord(selecting: behindLink) == nil)
            // The transient attach behind a link may itself be refused; either
            // way the registered record is not selected.
            #expect((try? EstateCatalog.open(selecting: behindLink))?.active.kind != .registered)
        }
    }

    /// An existing prefix directory with no name to probe gives no case
    /// answer, and no answer compares the absent tail exactly: a case variant
    /// attaches a transient on every volume, and no parent is asked in its
    /// place.
    @Test func anAbsentTailComparesExactlyWithoutACaseAnswer() throws {
        try withConfiguration { data in
            let empty = data.appendingPathComponent("Empty", isDirectory: true)
            try FileManager.default.createDirectory(at: empty, withIntermediateDirectories: true)
            var registering = try EstateCatalog.create()
            try registering.register(name: "work", directory: empty.appendingPathComponent("Work", isDirectory: true))
            let catalog = try EstateCatalog.open()
            #expect(try catalog.registeredRecord(selecting: empty.path + "/Work")?.name == "work")
            #expect(try catalog.registeredRecord(selecting: empty.path + "/WORK") == nil)
            #expect(try EstateCatalog.open(selecting: empty.path + "/WORK").active.kind == .transient)
        }
    }

    /// A relative directory is compared from the working directory, as the
    /// absolute path it names, so it finds the record registered there.
    @Test func aRelativeDirectoryComparesFromTheWorkingDirectory() throws {
        try withConfiguration { _ in
            var catalog = try EstateCatalog.create()
            let relative = "estate-catalog-relative-absent/Work"
            let working = FileManager.default.currentDirectoryPath
            try catalog.register(name: "rel", directory: URL(fileURLWithPath: working + "/" + relative, isDirectory: true))
            #expect(catalog.record(atDirectory: URL(fileURLWithPath: relative, isDirectory: true))?.name == "rel")
            #expect(!FileManager.default.fileExists(atPath: working + "/estate-catalog-relative-absent"))
        }
    }

    /// The case decision itself, independent of the volume the tests run on:
    /// a swapped spelling that looks up the same file and is not listed is a
    /// case-insensitive directory; two listed entries differing only in case
    /// are a case-sensitive one even when they are hard links to one file; a
    /// swapped spelling that looks up nothing, or a listing with no ASCII
    /// letter, answers no.
    @Test func caseDecisionReadsTheListingAndTheIdentities() {
        func identity(_ table: [String: UInt64]) -> (String) -> EstateCatalog.FileIdentity? {
            { name in table[name].map { EstateCatalog.FileIdentity(device: 1, inode: $0) } }
        }
        // Case-insensitive: only `Marker` is listed, `mARKER` finds the same file.
        #expect(EstateCatalog.caseInsensitivity(listing: ["Marker"], identity: identity(["Marker": 7, "mARKER": 7])))
        // Hard links `sentinel` and `SENTINEL`, both listed: case-sensitive.
        #expect(!EstateCatalog.caseInsensitivity(listing: ["sentinel", "SENTINEL"], identity: identity(["sentinel": 9, "SENTINEL": 9])))
        #expect(!EstateCatalog.caseInsensitivity(listing: ["SENTINEL", "sentinel"], identity: identity(["sentinel": 9, "SENTINEL": 9])))
        // Case-sensitive: the swapped spelling looks up nothing.
        #expect(!EstateCatalog.caseInsensitivity(listing: ["Marker"], identity: identity(["Marker": 7])))
        // A different file under the swapped spelling, not listed: no.
        #expect(!EstateCatalog.caseInsensitivity(listing: ["Marker"], identity: identity(["Marker": 7, "mARKER": 8])))
        // No ASCII letter to swap, or nothing listed: no answer, so no.
        #expect(!EstateCatalog.caseInsensitivity(listing: ["123", "_"], identity: identity(["123": 3])))
        #expect(!EstateCatalog.caseInsensitivity(listing: [], identity: identity([:])))
    }

    /// A probe needs both complete identities, including the volume and every
    /// identifier bit. Missing or mismatched evidence cannot license a fold.
    @Test func caseDecisionRequiresCompleteIdentityEvidence() {
        let original = EstateCatalog.FileIdentity(device: 3, inode: .max)
        func decide(_ original: EstateCatalog.FileIdentity?, _ variant: EstateCatalog.FileIdentity?) -> Bool {
            EstateCatalog.caseInsensitivity(listing: ["Marker"]) { name in
                switch name {
                case "Marker": original
                case "mARKER": variant
                default: nil
                }
            }
        }
        #expect(decide(original, original))
        #expect(!decide(nil, original))
        #expect(!decide(original, nil))
        #expect(!decide(nil, nil))
        #expect(!decide(original, .init(device: .max, inode: original.inode)))
        #expect(!decide(original, .init(device: original.device, inode: 7)))
    }

    /// Only ASCII letters are swapped; Unicode-only names give no probe, and
    /// a mixed name keeps its non-ASCII spelling intact.
    @Test func caseDecisionKeepsUnicodeProbeNamesExact() {
        #expect(!EstateCatalog.caseInsensitivity(listing: ["ÉİßΣ"]) { _ in
            Issue.record("no ASCII name to probe")
            return nil
        })
        let mixedName = EstateCatalog.caseInsensitivity(listing: ["ÉA"]) { name in
            #expect(name == "ÉA" || name == "Éa", "unexpected Unicode fold: \(name)")
            return .init(device: 1, inode: 9)
        }
        #expect(mixedName)
    }

    /// Normal and frozen selection use the same directory-local evidence and
    /// preserve the registered record without creating the absent estate.
    @Test func normalAndFrozenCaseSelectionKeepTheRegisteredRecord() throws {
        try withConfiguration { data in
            let real = try registeredAbsentEstate(in: data)
            let catalog = try EstateCatalog.open()
            let registered = try #require(catalog.record(named: "work"))
            let before = try Data(contentsOf: EstateCatalog.catalogURL)
            let insensitive = FileManager.default.fileExists(atPath: real.path + "/mARKER")
            let value = real.path + "/estates/WORK"
            #expect(try catalog.registeredRecord(selecting: value) == (insensitive ? registered : nil))
            for selected in [try EstateCatalog.open(selecting: value), try EstateCatalog.openFrozen(selecting: value)] {
                if insensitive {
                    #expect(selected.active == registered)
                    #expect(selected.records.map(\.name) == ["work", "default"])
                } else {
                    #expect(selected.active.kind == .transient)
                }
            }
            #expect(try Data(contentsOf: EstateCatalog.catalogURL) == before)
            #expect(!FileManager.default.fileExists(atPath: real.path + "/Estates"))
            #expect(!EstateCatalog.namesAreCaseInsensitive(in: real.path + "/not-created"))
        }
    }

    /// S-227 treats canonically equivalent absent names as one name on Swift's
    /// APFS target, for normal and frozen selection; Rust keeps them distinct.
    @Test func absentUnicodeSelectorNamesFollowTheTargetFilesystemIdentity() throws {
        try withConfiguration { data in
            let real = try registeredAbsentEstate(in: data)
            var catalog = try EstateCatalog.open()
            try catalog.register(name: "cafe", directory: real.appendingPathComponent("Estates/caf\u{E9}", isDirectory: true))
            let registered = try #require(catalog.record(named: "cafe"))
            let before = try Data(contentsOf: EstateCatalog.catalogURL)
            for value in [real.path + "/Estates/caf\u{E9}", real.path + "/Estates/cafe\u{301}"] {
                #expect(try catalog.registeredRecord(selecting: value) == registered)
                for selected in [try EstateCatalog.open(selecting: value), try EstateCatalog.openFrozen(selecting: value)] {
                    #expect(selected.active == registered)
                }
            }
            #expect(try Data(contentsOf: EstateCatalog.catalogURL) == before)
            #expect(!FileManager.default.fileExists(atPath: real.path + "/Estates"))
        }
    }

    /// Two hard links whose names differ only in case, in the registered
    /// estate's existing parent, on a case-sensitive volume: a case variant of
    /// the absent tail is a different directory and attaches a transient. Only
    /// a case-sensitive volume can hold the two names, so the test is disabled,
    /// with that reason, on a case-insensitive temporary volume (macOS APFS);
    /// the listing rule itself is pinned on every volume by
    /// `caseDecisionReadsTheListingAndTheIdentities`.
    @Test(.enabled(if: temporaryVolumeIsCaseSensitive,
                   "only a case-sensitive volume can hold `sentinel` and `SENTINEL`"))
    func hardLinksDifferingInCaseDoNotMakeACaseInsensitiveDirectory() throws {
        try withConfiguration { data in
            let parent = data.appendingPathComponent("hard", isDirectory: true)
            try FileManager.default.createDirectory(at: parent, withIntermediateDirectories: true)
            try Data().write(to: parent.appendingPathComponent("sentinel"))
            try FileManager.default.linkItem(at: parent.appendingPathComponent("sentinel"),
                                             to: parent.appendingPathComponent("SENTINEL"))
            var catalog = try EstateCatalog.create()
            try catalog.register(name: "work", directory: parent.appendingPathComponent("Estates/Work", isDirectory: true))
            let variant = parent.path + "/estates/work"
            #expect(try EstateCatalog.open().registeredRecord(selecting: variant) == nil)
            #expect(try EstateCatalog.open(selecting: variant).active.kind == .transient)
        }
    }
}
