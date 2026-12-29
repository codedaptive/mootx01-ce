// EstateOpenPostureTests+DecisionTable.swift
// EstateOpenPostureTests: the shared cross-port posture decision table (suite declared in EstateOpenPostureTests.swift).

import Foundation
import LocusKitEstateFixture
import MootProductIdentity
import PersistenceKit
import Testing
@testable import GeniusLocusKit
#if canImport(Security)
import Security
import PersistenceKitSQLite
#endif
#if os(macOS) && canImport(LocalAuthentication)
import LocalAuthentication
#endif
import EstateEncryption   // the R-93 guard's MigrationError, and the harness key file the table's harness rows write

extension EstateOpenPostureTests {

    // MARK: - The shared decision table

    private struct PostureRow: Decodable {
        let id: String
        let registered: Bool
        let declaresPlaintext: Bool
        let file: String
        let key: Bool
        let harness: Bool
        let expected: String
        /// Absent means false (the fixture's description).
        let encryptionPending: Bool?
        let manifest: String?
    }
    private struct PostureFixture: Decodable { let rows: [PostureRow] }

    /// Resolves Tests/Conformance/estate_open_posture_fixture.json relative to
    /// this file, the way the other cross-port fixtures are found.
    private func postureFixtureURL() -> URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Conformance")
            .appendingPathComponent("estate_open_posture_fixture.json")
    }

    private func outcomeName(_ run: () throws -> (encryption: EstateEncryptionConfig, posture: EstateOpenPosture.Posture,
                                                  declaration: EstateManifest.Encryption?)) -> String {
        do {
            let result = try run()
            switch result.posture {
            case .off:
                #expect(result.encryption.mode == .off)
                #expect(result.encryption.keyIdentifier == nil)
                return "off"
            case .newEncrypted: return "newEncrypted"
            case .newPlaintextDeclared: return "newPlaintextDeclared"
            case .existingEncrypted: return "existingEncrypted"
            case .existingPlaintext: return "existingPlaintext"
            }
        } catch let error as EstateOpenPosture.Error {
            switch error {
            case .encryptedEstateKeyMissing: return "encryptedEstateKeyMissing"
            case .encryptedManifestWithoutKey: return "encryptedManifestWithoutKey"
            case .keychainUnavailable: return "keychainUnavailable"
            case .malformedKey: return "malformedKey"
            case .unsupportedPlatform: return "unsupportedPlatform"
            case .backendHasNoDatabaseFile: return "backendHasNoDatabaseFile"
            case .manifestRefused: return "manifestRefused"
            case .estateFileHasOtherLinks: return "estateFileHasOtherLinks"
            case .preEncryptionOrphan: return "preEncryptionOrphan"
            case .newEstateRefused: return "newEstateRefused"
            case .estateEncryptionOff: return "estateEncryptionOff"
            case .plaintextDeclared: return "plaintextDeclared"
            case .keyConflict: return "keyConflict"
            case .declarationContradictsEncryptedFile: return "declarationContradictsEncryptedFile"
            }
        } catch {
            return "\(error)"
        }
    }

    /// Every row of the shared decision table for this build. An explicit manifest
    /// wins; when omitted, declaresPlaintext maps true to plaintext and false to absent.
    /// An absent manifest is driven through `resolve(databaseURL:registered:manifest:)`.
    /// A row with a manifest writes its own estate.json with the catalog's writer and is driven
    /// through `resolve(for:)`, the record form, which runs the catalog's manifest
    /// gate and takes the declaration from the manifest. The Rust twin
    /// (`estate_open_posture::tests::posture_table_matches_the_shared_fixture`)
    /// reads the same file, filters rows by the harness-keyfile build feature,
    /// and skips link-count rows off Unix.
    /// Key-bearing rows use an in-memory custody (S-324, R-326). The probe
    /// determines whether this platform can exercise them; skipped rows are
    /// counted and reported rather than silently passed.
    @Test("The posture decision table matches the shared cross-port fixture row by row")
    func postureTableMatchesTheSharedFixture() throws {
        let custody = InMemoryEstateKeyCustody()
        let fixture = try JSONDecoder().decode(PostureFixture.self, from: Data(contentsOf: postureFixtureURL()))
        #expect(fixture.rows.count >= 12, "the table has at least the twelve shipping rows")
        #if MOOTX01_HARNESS_KEYFILE
        let harnessBuild = true
        #else
        let harnessBuild = false
        #endif
        let rows = fixture.rows.filter { $0.harness == harnessBuild }
        // Probe once: can the in-memory custody mint an estate key here?
        let keychainUsable: Bool = {
            guard EstateOpenPosture.isKeyCustodyAvailable else { return false }
            let probe = TestScratch.directory
                .appendingPathComponent("posture-table-probe-\(UUID().uuidString)/estate.sqlite")
            return (try? EstateOpenPosture.provideKey(databaseURL: probe, manifest: nil, custody: custody)) != nil
        }()
        var exercised = 0
        var skipped: [String] = []
        for row in rows {
            let directory = try makeTempDirectory()
            defer { cleanup(directory) }
            let databaseURL = directory.appendingPathComponent("estate.sqlite")

            // A row needs a key when the fixture says one exists, or when the
            // expected outcome creates one (the shipping absent-registered row).
            let needsKeychain = !harnessBuild && (row.key || row.expected == "newEncrypted")
            if needsKeychain && !keychainUsable {
                skipped.append(row.id)
                continue
            }
            // The key is set up BEFORE the file is written: `provideKey`
            // creates a first key only while no ciphertext file is there.
            if row.key {
                #if MOOTX01_HARNESS_KEYFILE
                // In a harness build the key is the file beside the database.
                _ = try EstateEncryptionMigrator.loadOrCreateInstallKey(inDirectory: directory)
                #else
                // A shipping row uses an in-memory key for the path. The
                // probe passed, so a failure here is a finding, not a skip.
                _ = try EstateOpenPosture.provideKey(databaseURL: databaseURL, manifest: nil, custody: custody)
                #endif
            }
            switch row.file {
            case "absent": break
            // A zero-length file opens as a new estate, as if absent.
            case "empty": try Data().write(to: databaseURL)
            case "plaintext": try Data("SQLite format 3\u{0} and a body".utf8).write(to: databaseURL)
            case "ciphertext": try ciphertextBytes(seed: 53).write(to: databaseURL)
            // A zero-length file with a second hard link (R-55).
            case "emptyLinked":
                try Data().write(to: databaseURL)
                try FileManager.default.linkItem(at: databaseURL,
                                                 to: directory.appendingPathComponent("another-name.sqlite"))
            // R-93: no file at the canonical path and a plaintext aside beside it,
            // the `.pre-encryption` a failed swap left. Written only here, after the
            // key setup above, which needs nothing at the path.
            case "orphaned":
                try plaintextAsideBytes().write(to: directory.appendingPathComponent("estate.sqlite.pre-encryption"))
            // R-93 over a zero-length file: the canonical file is empty with one link and
            // the same aside sits beside it. EstateEncryption's guard treats an empty
            // canonical file as missing, so the open refuses it as orphaned. Written after
            // the key setup above, like `orphaned`.
            case "emptyOrphaned":
                try Data().write(to: databaseURL)
                try plaintextAsideBytes().write(to: directory.appendingPathComponent("estate.sqlite.pre-encryption"))
            // R-55 with the R-93 aside beside it: the other-links check runs before the
            // orphan check, so the open refuses it as other links.
            case "emptyLinkedOrphaned":
                try Data().write(to: databaseURL)
                try FileManager.default.linkItem(at: databaseURL,
                                                 to: directory.appendingPathComponent("another-name.sqlite"))
                try plaintextAsideBytes().write(to: directory.appendingPathComponent("estate.sqlite.pre-encryption"))
            default: Issue.record("\(row.id): unknown file state \(row.file)"); continue
            }
            // The explicit manifest column wins, including "absent". Only rows
            // without it use the older plaintext declaration. Write any manifest
            // after key and file setup so an encrypted declaration cannot block setup.
            let declared = row.manifest ?? (row.declaresPlaintext ? "plaintext" : "absent")
            let outcome: String
            if declared == "absent" {
                outcome = outcomeName {
                    try EstateOpenPosture.resolve(databaseURL: databaseURL, registered: row.registered,
                                                  manifest: nil, custody: custody)
                }
            } else {
                guard let encryption = EstateManifest.Encryption(rawValue: declared) else {
                    Issue.record("\(row.id): unknown manifest \(declared)"); continue
                }
                let record = EstateRecord(name: directory.lastPathComponent, directory: directory,
                                          kind: row.registered ? .registered : .transient)
                try EstateCatalog.writeManifest(EstateManifest(
                    name: record.name, schemaVersion: GeniusLocusKitSchema.version, formatVersion: .current,
                    encryption: encryption, created: "2026-09-08T00:00:00Z"), to: record)
                outcome = outcomeName { try EstateOpenPosture.resolve(for: record, custody: custody) }
                if row.expected == "off" {
                    let direct = try EstateOpenPosture.resolveWithKeyOrigin(databaseURL: databaseURL, registered: row.registered,
                                                                            manifest: .off, custody: custody)
                    let fromRecord = try EstateOpenPosture.resolveWithKeyOrigin(for: record, custody: custody)
                    #expect(direct.encryption.mode == .off, "row \(row.id): URL encryption")
                    #expect(direct.posture == .off, "row \(row.id): URL posture")
                    #expect(direct.keyOrigin == nil, "row \(row.id): URL key origin")
                    #expect(fromRecord.encryption.mode == .off, "row \(row.id): record encryption")
                    #expect(fromRecord.posture == .off, "row \(row.id): record posture")
                    #expect(fromRecord.keyOrigin == nil, "row \(row.id): record key origin")
                    #if !MOOTX01_HARNESS_KEYFILE
                    #expect(estateKeyItemCount(for: databaseURL, custody: custody) == (row.key ? 1 : 0),
                            "row \(row.id): custody item count")
                    #endif
                    #expect(try EstateOpenPosture.encryptionPending(for: record, custody: custody) == false,
                            "row \(row.id): record encryption pending")
                }
            }
            #expect(outcome == row.expected, "row \(row.id)")
            if row.expected.hasPrefix("existing") || row.expected.hasPrefix("new") || row.expected == "off" {
                let pending = try EstateOpenPosture.encryptionPending(databaseURL: databaseURL, registered: row.registered, custody: custody)
                #expect(pending == (row.encryptionPending ?? false), "row \(row.id): encryption pending")
            }
            exercised += 1
        }
        #expect(exercised + skipped.count == rows.count, "every row of this build's half was either exercised or counted as skipped")
        #expect(skipped.isEmpty || !keychainUsable,
                "key-bearing rows were skipped when custody is usable: \(skipped)")
        if !skipped.isEmpty {
            // Reported as a known issue, not hidden and not a failure: the
            // table was only partly proven on this runner.
            withKnownIssue("Key custody unavailable on this runner; \(skipped.count) key-bearing rows skipped: \(skipped)") {
                Issue.record("skipped rows: \(skipped)")
            }
        }
        let keyBearing = rows.filter { !harnessBuild && ($0.key || $0.expected == "newEncrypted") }.count
        #expect(exercised >= rows.count - keyBearing, "at most the \(keyBearing) key-bearing shipping rows may be skipped (\(exercised) of \(rows.count) exercised)")
    }
}
