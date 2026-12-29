import Foundation
import Testing
@testable import VaultKit
import VaultKitTestSupport

@Suite("VaultExportManifest")
struct VaultExportManifestTests {
    private let date = Date(timeIntervalSince1970: 1_700_000_000)
    private let empty = #"{"version":2,"exportedAt":"old","noteCount":0,"files":{}}"#
    private let golden = #"{"exportedAt":"2023-11-14T22:13:20Z","files":{"Café/Crème.md":{"drawerID":"C1234567-89AB-CDEF-8123-456789ABCDEF","sha256":"364046a7365569d1d81df151c65c3c3ab4153c1e173f98e5835a9f3fc63eeb41"},"Chem/Benzene.md":{"drawerID":"A1234567-89AB-CDEF-8123-456789ABCDEF","sha256":"663e685659a6bd05da6760d9bba150bb54c68951fb925fa0bb93681966666a07"},"NoRow.md":{"sha256":"f53b1c2daa3af0076defdb202bc9f68ce573da126d63f03a4f1ecf8e5e3bb814"},"Root.md":{"drawerID":"B1234567-89AB-CDEF-8123-456789ABCDEF","sha256":"a1599eff61b042ea5495854ea388a50a49b79454f7bfa7fca82f1e0eb3861a36"}},"noteCount":4,"version":2}"#

    private func decode(_ json: String) throws -> VaultExportManifest {
        try VaultExportManifest.decode(Data(json.utf8))
    }

    @Test(arguments: ["1e400", "-1e400", "1e-400", "0.1234567890123456789012345678901234567890123456789012345678901234567890", String(repeating: "9", count: 400)])
    func extremeUnknownNumbersSurviveMerge(number: String) {
        let input = #"{"version":2,"exportedAt":"old","noteCount":1,"files":{"keep.md":{"sha256":"old","n":"# + number + #"}},"n":"# + number + "}"
        let expected = #"{"exportedAt":"2023-11-14T22:13:20Z","files":{"keep.md":{"n":"# + number + #", "sha256":"old"},"other.md":{"sha256":"new"}},"n":"# + number + #", "noteCount":2,"version":2}"#
        let canonical = expected.replacingOccurrences(of: ", ", with: ",")
        let result = Result { try decode(input).merging(["other.md": .init(sha256: "new", drawerID: nil)], stampedAt: date) }
        #expect((try? result.get()).map { String(decoding: $0.encoded(), as: UTF8.self) } == canonical)
    }

    @Test func memoryManifestPreservesExtremeUnknownNumbers() {
        let input = #"{"version":2,"exportedAt":"old","noteCount":1,"files":{"keep.md":{"sha256":"old","n":1e400}},"n":-1e400}"#
        let expected = #"{"exportedAt":"2023-11-14T22:13:20Z","files":{"keep.md":{"n":1e400,"sha256":"old"},"other.md":{"sha256":"new"}},"n":-1e400,"noteCount":2,"version":2}"#
        let files = MemoryResidentVaultFiles()
        let url = files.vaultURL.appendingPathComponent(".moot/export-manifest.json")
        files.write(input, to: url)
        let result = Result { try files.mergeManifest(["other.md": .init(sha256: "new", drawerID: nil)], stampedAt: date); return try files.read(url) }
        #expect((try? result.get()) == expected)
    }

    @Test func goldenMerge() throws {
        let inputs: [String: (String, String?)] = [
            "Chem/Benzene.md": ("Benzene ring", "A1234567-89AB-CDEF-8123-456789ABCDEF"),
            "Root.md": ("Root note", "B1234567-89AB-CDEF-8123-456789ABCDEF"),
            "Café/Crème.md": ("Crème brûlée", "C1234567-89AB-CDEF-8123-456789ABCDEF"),
            "NoRow.md": ("Unowned", nil)
        ]
        let stamps = inputs.mapValues { VaultExportManifestEntry(sha256: VaultExportManifestEntry.sha256Hex(of: $0.0), drawerID: $0.1) }
        let merged = try decode(empty).merging(stamps, stampedAt: date)
        #expect(merged.encoded() == Data(golden.utf8))
        #expect(VaultExportManifest.relativePath == ".moot/export-manifest.json")
        #expect(VaultExportManifest.schemaVersion == 2)
    }

    @Test func goldenDecodeEncode() throws {
        #expect(try decode(golden).encoded() == Data(golden.utf8))
    }

    @Test func canonicalEscapesAndUnknownValues() throws {
        let input = #"{"version" : 2, "noteCount" : 1, "files" : {"a\/b.md" : {"sha256" : "abc", "drawerID" : "ROW", "extra" : 7}}, "exportedAt" : "2023-11-14T22:13:20Z", "unknown" : "quote \" slash \\ newline\n tab\t control\u0001"}"#
        let expected = #"{"exportedAt":"2023-11-14T22:13:20Z","files":{"a/b.md":{"drawerID":"ROW","extra":7,"sha256":"abc"}},"noteCount":1,"unknown":"quote \" slash \\ newline\n tab\t control\u0001","version":2}"#
        #expect(try decode(input).encoded() == Data(expected.utf8))
        #expect(try decode(expected).encoded() == Data(expected.utf8))
    }

    @Test func largeUnknownIntegerSurvivesUnrelatedMerge() throws {
        let input = #"{"version":2,"exportedAt":"old","noteCount":1,"files":{"keep.md":{"sha256":"old","big":9007199254740993}},"big":9007199254740993}"#
        let result = try decode(input).merging(["other.md": .init(sha256: "new", drawerID: nil)], stampedAt: date)
        let expected = #"{"big":9007199254740993,"exportedAt":"2023-11-14T22:13:20Z","files":{"keep.md":{"big":9007199254740993,"sha256":"old"},"other.md":{"sha256":"new"}},"noteCount":2,"version":2}"#
        #expect(String(decoding: result.encoded(), as: UTF8.self) == expected)
    }

    @Test func unknownNumbersKeepTheirText() throws {
        let input = #"{"version":2,"exportedAt":"old","noteCount":1,"files":{"keep.md":{"sha256":"old","nested":[7.0,{"exponent":1e2,"negativeZero":-0}]}},"integer":123456789012345678901234567890,"pi":3.141592653589793238462643383279}"#
        let expected = #"{"exportedAt":"old","files":{"keep.md":{"nested":[7.0,{"exponent":1e2,"negativeZero":-0}],"sha256":"old"}},"integer":123456789012345678901234567890,"noteCount":1,"pi":3.141592653589793238462643383279,"version":2}"#
        #expect(String(decoding: try decode(input).encoded(), as: UTF8.self) == expected)
    }

    @Test func knownIntegerKeysAcceptExactForms() throws {
        let input = #"{"version":2.0,"exportedAt":"old","noteCount":1e0,"files":{"a.md":{"sha256":"abc"}}}"#
        let manifest = try decode(input)
        let expected = #"{"exportedAt":"old","files":{"a.md":{"sha256":"abc"}},"noteCount":1,"version":2}"#
        #expect(manifest.version == 2)
        #expect(manifest.noteCount == 1)
        #expect(manifest.encoded() == Data(expected.utf8))
    }

    @Test func duplicateKeysMatchDecoder() throws {
        let input = #"{"x":"a","x":"b","version":2,"exportedAt":"old","noteCount":0,"files":{}}"#
        let expected = #"{"exportedAt":"old","files":{},"noteCount":0,"version":2,"x":"a"}"#
        #expect(String(decoding: try decode(input).encoded(), as: UTF8.self) == expected)
    }

    @Test func sha256KnownAnswer() {
        #expect(VaultExportManifestEntry.sha256Hex(of: "abc") == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    }

    @Test func stampedEntryReplacedWhole() throws {
        let input = #"{"version":2,"exportedAt":"old","noteCount":1,"files":{"a.md":{"sha256":"old","drawerID":"old-row","extra":true}}}"#
        let result = try decode(input).merging(["a.md": .init(sha256: "new", drawerID: nil)], stampedAt: date)
        let expected = #"{"exportedAt":"2023-11-14T22:13:20Z","files":{"a.md":{"sha256":"new"}},"noteCount":1,"version":2}"#
        #expect(result.encoded() == Data(expected.utf8))
    }

    @Test func unstampedEntryPreservesAllKeys() throws {
        let input = #"{"version":2,"exportedAt":"old","noteCount":1,"files":{"a.md":{"sha256":"old","drawerID":"old-row","extra":true}}}"#
        let result = try decode(input).merging(["b.md": .init(sha256: "new", drawerID: nil)], stampedAt: date)
        let expected = #"{"exportedAt":"2023-11-14T22:13:20Z","files":{"a.md":{"drawerID":"old-row","extra":true,"sha256":"old"},"b.md":{"sha256":"new"}},"noteCount":2,"version":2}"#
        #expect(result.encoded() == Data(expected.utf8))
    }

    @Test func topLevelUnknownSurvivesMerge() throws {
        let input = #"{"version":2,"exportedAt":"old","noteCount":0,"files":{},"future":{"nested":[true,null,3]}}"#
        let result = try decode(input).merging([:], stampedAt: date)
        let expected = #"{"exportedAt":"2023-11-14T22:13:20Z","files":{},"future":{"nested":[true,null,3]},"noteCount":0,"version":2}"#
        #expect(result.encoded() == Data(expected.utf8))
    }

    @Test func legacyEntriesDropped() throws {
        let input = #"{"exportedAt":"old","noteCount":1,"files":{"old.md":{"sha256":"old"}},"future":true}"#
        let legacy = try decode(input)
        #expect(legacy.version == nil)
        let result = legacy.merging(["new.md": .init(sha256: "new", drawerID: nil)], stampedAt: date)
        let expected = #"{"exportedAt":"2023-11-14T22:13:20Z","files":{"new.md":{"sha256":"new"}},"future":true,"noteCount":1,"version":2}"#
        #expect(result.encoded() == Data(expected.utf8))
    }

    @Test func ariaPrettyManifest() throws {
        let json = #"""
        {
          "exportedAt" : "2023-11-14T22:13:20Z",
          "files" : { "Chem\/Benzene.md" : { "sha256" : "abc" } },
          "noteCount" : 1,
          "version" : 2
        }
        """#
        let manifest = try decode(json)
        #expect(manifest.files.keys.sorted() == ["Chem/Benzene.md"])
        #expect(manifest.files["Chem/Benzene.md"]?.sha256 == "abc")
        #expect(manifest.files["Chem/Benzene.md"]?.drawerID == nil)
    }

    @Test func futureVersionDecodes() throws {
        let manifest = try decode(#"{"version":3,"exportedAt":"old","noteCount":0,"files":{}}"#)
        #expect(manifest.version == 3)
    }

    @Test func malformedManifestThrowsAdapterError() throws {
        for input in [#"[]"#, #"{"version":2,"exportedAt":"x","noteCount":0,"files":[]}"#, #"{"version":2,"exportedAt":"x","noteCount":1,"files":{"x":{}}}"#, #"{"version":2,"exportedAt":"x","noteCount":1,"files":{"x":{"sha256":3}}}"#] {
            do {
                _ = try decode(input)
                Issue.record("Expected adapterError for \(input)")
            } catch VaultKitError.adapterError {
            } catch {
                Issue.record("Expected adapterError, got \(error)")
            }
        }
    }

    @Test func memoryManifestRoundTripAndHiddenFromNotes() throws {
        let files = MemoryResidentVaultFiles()
        let url = files.vaultURL.appendingPathComponent(".moot/export-manifest.json")
        files.write(empty, to: url)
        try files.mergeManifest(["a.md": .init(sha256: "hash", drawerID: "row")], stampedAt: date)
        let expected = #"{"exportedAt":"2023-11-14T22:13:20Z","files":{"a.md":{"drawerID":"row","sha256":"hash"}},"noteCount":1,"version":2}"#
        #expect(try files.read(url) == expected)
        let manifest = try #require(try files.readManifest())
        #expect(manifest.encoded() == Data(expected.utf8))
        #expect(files.markdownModificationDates().isEmpty)
        #expect(try files.notes(includingPaths: nil).isEmpty)
    }
}
