import Foundation
import PersistenceKit
import Testing
@testable import GeniusLocusKit
#if canImport(Security)
import PersistenceKitSQLite
#endif

#if os(macOS) && canImport(Security) && canImport(LocalAuthentication)
@Suite("EstateOpenPosture: an off estate has no key", .serialized, .scratchDirectory)
struct EstateOpenPostureOffKeyTests {

    private func makeRecord() throws -> EstateRecord {
        let directory = TestScratch.directory.appendingPathComponent("off-key-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        return EstateRecord(name: directory.lastPathComponent, directory: directory, kind: .registered)
    }

    private func custodyHoldingKey(for record: EstateRecord) throws -> RecordingEstateCustody {
        let custody = RecordingEstateCustody()
        try custody.backing.storeKey(Data(repeating: 42, count: 32),
                                     account: KeychainKeyStore.estateAccount(for: record.databaseURL), accessGroup: nil)
        custody.reset()
        return custody
    }

    private func writeManifest(_ encryption: EstateManifest.Encryption, to record: EstateRecord) throws {
        try EstateCatalog.writeManifest(EstateManifest(name: record.name, schemaVersion: 1, formatVersion: .current,
                                                       encryption: encryption, created: "2026-09-08T00:00:00Z"), to: record)
    }

    @Test("Key calls refuse an off estate before any custody read", arguments: [
        (.absent, nil),
        (.empty, Data()),
        (.plaintext, Data("SQLite format 3\u{0} and a body".utf8)),
        (.ciphertext, Data(repeating: 0xA7, count: 4096)),
    ] as [(EstateOpenPosture.FileState, Data?)])
    func keyCallsRefuseAnOffEstate(state: EstateOpenPosture.FileState, contents: Data?) throws {
        let record = try makeRecord()
        defer { try? FileManager.default.removeItem(at: record.directory) }
        let url = record.databaseURL
        let custody = try custodyHoldingKey(for: record)
        try contents?.write(to: url)
        try writeManifest(.off, to: record)
        try #require(EstateOpenPosture.fileState(at: url) == state)

        let calls: [(name: String, run: () throws -> Void)] = [
            ("provideKeyWithOrigin(for:)", { _ = try EstateOpenPosture.provideKeyWithOrigin(for: record, custody: custody) }),
            ("provideKey(for:)", { _ = try EstateOpenPosture.provideKey(for: record, custody: custody) }),
            ("provideKeyWithOrigin(databaseURL:) declared off",
             { _ = try EstateOpenPosture.provideKeyWithOrigin(databaseURL: url, manifest: .off, custody: custody) }),
            ("provideKeyWithOrigin(databaseURL:) declared plaintext",
             { _ = try EstateOpenPosture.provideKeyWithOrigin(databaseURL: url, manifest: .plaintext, custody: custody) }),
            ("provideKeyWithOrigin(databaseURL:) declared encrypted",
             { _ = try EstateOpenPosture.provideKeyWithOrigin(databaseURL: url, manifest: .encrypted, custody: custody) }),
            ("provideKeyWithOrigin(databaseURL:) undeclared",
             { _ = try EstateOpenPosture.provideKeyWithOrigin(databaseURL: url, manifest: nil, custody: custody) }),
            ("existingKey(databaseURL:)", { _ = try EstateOpenPosture.existingKey(databaseURL: url, custody: custody) }),
        ]
        for call in calls {
            let error = #expect(throws: EstateOpenPosture.Error.self, "\(call.name)") { try call.run() }
            guard case .estateEncryptionOff(let refused)? = error else {
                Issue.record("\(call.name): expected estateEncryptionOff, got \(String(describing: error))")
                continue
            }
            #expect(refused.path == url.path, "\(call.name)")
            #expect(error?.description
                == "the estate at \(url.path) records encryption off: it has no key, and none is read, made or restored for it",
                "\(call.name)")
        }

        #expect(custody.calls == 0)
        #expect(custody.backing.itemCount(account: KeychainKeyStore.estateAccount(for: url)) == 1)
        #expect(FileManager.default.contents(atPath: url.path) == contents)
    }

    @Test("URL key calls refuse a refused directory manifest before any custody read", arguments: [
        ("foreign-name", false, "existing"), ("foreign-name", true, "existing"),
        ("not-json", false, "existing"), ("not-json", true, "existing"),
        ("foreign-name", false, "origin"), ("foreign-name", true, "origin"),
        ("not-json", false, "origin"), ("not-json", true, "origin"),
        ("foreign-name", false, "key"), ("foreign-name", true, "key"),
        ("not-json", false, "key"), ("not-json", true, "key"),
    ])
    func urlKeyCallsRefuseManifest(row: String, ciphertext: Bool, call: String) throws {
        let record = try makeRecord()
        defer { try? FileManager.default.removeItem(at: record.directory) }
        let custody = try custodyHoldingKey(for: record)
        let url = record.databaseURL
        let contents = ciphertext ? Data(repeating: 0xA7, count: 4096) : nil
        try contents?.write(to: url)
        if row == "foreign-name" {
            try writeManifest(.off, to: EstateRecord(name: "someone-else", directory: record.directory, kind: .registered))
        } else {
            try Data("not JSON".utf8).write(to: record.manifestURL)
        }
        let account = KeychainKeyStore.estateAccount(for: url)
        let count = custody.backing.itemCount(account: account)
        let error = #expect(throws: EstateOpenPosture.Error.self) {
            switch call {
            case "existing": _ = try EstateOpenPosture.existingKey(databaseURL: url, custody: custody)
            case "origin": _ = try EstateOpenPosture.provideKeyWithOrigin(databaseURL: url, manifest: nil, custody: custody)
            case "key": _ = try EstateOpenPosture.provideKey(databaseURL: url, manifest: nil, custody: custody)
            default: Issue.record("unknown call \(call)")
            }
        }
        if case .manifestRefused? = error {} else {
            Issue.record("expected manifestRefused, got \(String(describing: error))")
        }
        #expect(custody.calls == 0)
        #expect(custody.backing.itemCount(account: account) == count)
        #expect(FileManager.default.contents(atPath: url.path) == contents)
    }

    @Test("URL resolution reads the directory's declaration for the decision when none is supplied, and for key effects when one is", arguments: [
        "absent-off", "ciphertext-off", "ciphertext-explicit-encrypted", "absent-explicit-encrypted",
        "foreign-name", "symlink", "explicit-plaintext",
    ])
    func resolveWithKeyOriginUsesDirectoryManifest(row: String) throws {
        let record = try makeRecord()
        defer { try? FileManager.default.removeItem(at: record.directory) }
        let custody = try (row == "foreign-name" ? RecordingEstateCustody() : custodyHoldingKey(for: record))
        let account = KeychainKeyStore.estateAccount(for: record.databaseURL)
        let ciphertext = Data(repeating: 0xA7, count: 4096)
        if row.hasPrefix("ciphertext") { try ciphertext.write(to: record.databaseURL) }
        if row == "foreign-name" {
            try writeManifest(.off, to: EstateRecord(name: "someone-else", directory: record.directory, kind: .registered))
        } else if row != "symlink" {
            try writeManifest(.off, to: record)
        }
        if row == "symlink" {
            let outside = TestScratch.directory.appendingPathComponent("outside-\(UUID().uuidString)")
            defer { try? FileManager.default.removeItem(at: outside) }
            try Data("SQLite format 3\u{0} and a body".utf8).write(to: outside)
            try FileManager.default.createSymbolicLink(at: record.databaseURL, withDestinationURL: outside)
            let error = #expect(throws: EstateOpenPosture.Error.self) {
                _ = try EstateOpenPosture.resolveWithKeyOrigin(databaseURL: record.databaseURL, registered: true, manifest: nil, custody: custody)
            }
            if case .manifestRefused? = error {} else {
                Issue.record("expected manifestRefused, got \(String(describing: error))")
            }
            #expect(custody.calls == 0)
            return
        }
        let manifest: EstateManifest.Encryption? = row.hasSuffix("explicit-encrypted") ? .encrypted : (row == "explicit-plaintext" ? .plaintext : nil)
        if row == "foreign-name" || row == "ciphertext-off" || row.hasSuffix("explicit-encrypted") {
            let error = #expect(throws: EstateOpenPosture.Error.self) {
                _ = try EstateOpenPosture.resolveWithKeyOrigin(databaseURL: record.databaseURL, registered: true, manifest: manifest, custody: custody)
            }
            switch row {
            case "foreign-name":
                if case .manifestRefused? = error {} else {
                    Issue.record("expected manifestRefused, got \(String(describing: error))")
                }
            case "ciphertext-off":
                if case .declarationContradictsEncryptedFile(_, .off)? = error {} else {
                    Issue.record("expected declarationContradictsEncryptedFile(off), got \(String(describing: error))")
                }
            case "ciphertext-explicit-encrypted":
                if case .encryptedEstateKeyMissing? = error {} else {
                    Issue.record("expected encryptedEstateKeyMissing, got \(String(describing: error))")
                }
                #expect(error?.description.contains("records encryption off: it has no key, and none is read, made or restored for it") == true)
            default:
                if case .estateEncryptionOff? = error {} else {
                    Issue.record("expected estateEncryptionOff, got \(String(describing: error))")
                }
            }
        } else {
            do {
                let result = try EstateOpenPosture.resolveWithKeyOrigin(databaseURL: record.databaseURL, registered: true, manifest: manifest, custody: custody)
                #expect(result.encryption.mode == (row == "explicit-plaintext" ? .plaintext : .off))
                #expect(result.posture == (row == "explicit-plaintext" ? .newPlaintextDeclared : .off))
                #expect(result.keyOrigin == nil)
            } catch {
                Issue.record("expected a resolved posture, got \(error)")
            }
        }
        #expect(custody.calls == 0)
        #expect(custody.backing.itemCount(account: account) == (row == "foreign-name" ? 0 : 1))
        #expect(FileManager.default.contents(atPath: record.databaseURL.path) == (row.hasPrefix("ciphertext") ? ciphertext : nil))
    }

    @Test("An explicit encrypted declaration resolves despite a foreign off manifest")
    func explicitEncryptedResolvesWithForeignOffManifest() throws {
        let record = try makeRecord()
        defer { try? FileManager.default.removeItem(at: record.directory) }
        let custody = try custodyHoldingKey(for: record)
        try Data(repeating: 0xA7, count: 4096).write(to: record.databaseURL)
        try writeManifest(.off, to: EstateRecord(name: "someone-else", directory: record.directory, kind: .registered))
        let result = try EstateOpenPosture.resolveWithKeyOrigin(databaseURL: record.databaseURL, registered: true, manifest: .encrypted, custody: custody)
        #expect(result.encryption.mode == .fullDatabase)
        #expect(result.posture == .existingEncrypted)
        #expect(result.keyOrigin == .existing)
        #expect(custody.calls > 0)
    }

    @Test("A renamed registered record resolves its encrypted file")
    func renamedRecordResolvesExistingEncrypted() throws {
        let original = try makeRecord()
        defer { try? FileManager.default.removeItem(at: original.directory) }
        let record = EstateRecord(name: "renamed-estate", directory: original.directory, kind: .registered)
        let custody = try custodyHoldingKey(for: record)
        try Data(repeating: 0xA7, count: 4096).write(to: record.databaseURL)
        try writeManifest(.encrypted, to: record)
        let result = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
        #expect(result.encryption.mode == .fullDatabase)
        #expect(result.posture == .existingEncrypted)
        #expect(result.keyOrigin == .existing)
        #expect(custody.calls > 0)
    }

    @Test("A bare database filename names the current directory")
    func directoryRecordUsesCurrentDirectoryForBareFile() {
        let record = EstateOpenPosture.directoryRecord(URL(fileURLWithPath: "estate.sqlite"))
        #expect(record.name == URL(fileURLWithPath: FileManager.default.currentDirectoryPath).lastPathComponent)
    }

    @Test("The directory record keeps the parent and takes its name lossily", arguments: [
        ([0x63, 0x61, 0x66, 0xFF], "caf\u{FFFD}"),
        ([0x63, 0x61, 0x66], "caf"),
    ] as [([UInt8], String)])
    func directoryRecordUsesTheLossyDirectoryName(component: [UInt8], expectedName: String) {
        // In memory only: APFS refuses a directory name that is not UTF-8.
        let parent = Array("/tmp/glk-scratch/".utf8) + component
        let database = (parent + Array("/estate.sqlite".utf8) + [0]).map(CChar.init(bitPattern:))
        let url = URL(fileURLWithFileSystemRepresentation: database, isDirectory: false, relativeTo: nil)

        let record = EstateOpenPosture.directoryRecord(url)

        #expect(record.name == expectedName)
        let directory = record.directory.withUnsafeFileSystemRepresentation { path in
            path.map { Array(UnsafeRawBufferPointer(start: $0, count: strlen($0))) }
        }
        // EstateRecord stores a standardized URL, and Foundation re-encodes a non-UTF-8
        // byte there as U+FFFD; such a directory cannot exist on APFS, so only the
        // UTF-8 row pins the directory bytes.
        if component.allSatisfy({ $0 < 0x80 }) {
            #expect(directory == parent)
        }
    }
}
#endif
