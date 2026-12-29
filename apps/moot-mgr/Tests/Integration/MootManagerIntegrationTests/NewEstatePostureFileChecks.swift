// NewEstatePostureFileChecks.swift
//
// File fixtures and checks of the new-estate posture suites.

#if canImport(Security)
import Testing
import Foundation
import Synchronization
@testable import MootManager
@testable import MootManagerTestSupport
@_spi(Testing) import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport

// MARK: - File fixtures and checks

/// The `.sqlite` files directly in `dir`, by name, sorted. A directory that does not
/// exist holds none.
func sqliteFileNames(in dir: URL) -> [String] {
    let names = (try? FileManager.default.contentsOfDirectory(atPath: dir.path)) ?? []
    return names.filter { $0.hasSuffix(".sqlite") }.sorted()
}

/// The estate files in `dir`: `.sqlite` files whose stem is a UUID. The admin engine
/// names each new estate's file that way. Other databases the kit may keep beside
/// an estate are not counted here.
func estateFileNames(in dir: URL) -> [String] {
    sqliteFileNames(in: dir).filter { name in
        UUID(uuidString: String(name.dropLast(".sqlite".count))) != nil
    }
}

/// What the first bytes of a database file say about its form.
enum HeaderForm: Equatable {
    case plaintext
    case ciphertext
    /// Fewer than 16 bytes: neither proven plaintext nor proven ciphertext.
    case tooShort
}

/// Classifies a database file by its first 16 bytes.
func headerForm(of url: URL) throws -> HeaderForm {
    let data = try Data(contentsOf: url)
    guard data.count >= plaintextMagic.count else { return .tooShort }
    return Data(data.prefix(plaintextMagic.count)) == plaintextMagic ? .plaintext : .ciphertext
}

/// Asserts that `estates` holds exactly one estate file, that the file is ciphertext,
/// and that it opens with the directory's key. The open is the proof that the key
/// really encrypts the file: a wrong key cannot open it.
func expectOneCiphertextEstate(_ fx: PostureFixture) throws {
    let names = estateFileNames(in: fx.estates)
    #expect(names.count == 1, "one new estate file expected, found \(names)")
    let file = fx.estates.appendingPathComponent(try #require(names.first, "no estate file was created"))
    #expect(try headerForm(of: file) == .ciphertext,
            "the new estate file must be ciphertext, not a plaintext SQLite file")
    let key = try #require(try fx.store.loadExistingKey(),
                           "an encrypted estate needs the directory key, and there is none")
    _ = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: file),
        encryptionConfig: .fullDatabase(key: key)))
}

/// True when `text` names the same directory as `url`, with symbolic links resolved
/// on both sides. The temporary directory on macOS is reached through `/var`, which
/// links to `/private/var`.
func namesSameDirectory(_ text: String, _ url: URL) -> Bool {
    URL(fileURLWithPath: text).resolvingSymlinksInPath().standardizedFileURL.path
        == url.resolvingSymlinksInPath().standardizedFileURL.path
}
#endif
