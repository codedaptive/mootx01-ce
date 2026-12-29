// AtomicKeyCreateTests.swift
//
// Atomic key create (K1-K9).
//
// createKeyFile stages the key in a temp `.db.key.create-<16 hex>` in the key
// directory (0600, filled and flushed), then publishes it at `db.key` with a hard
// link, which never replaces an entry, and removes the temp. When the key
// directory cannot hold a hard link (EPERM, EXDEV, ENOTSUP, EOPNOTSUPP) the create
// refuses with `installKeyUnavailable` and writes nothing at `db.key`: a key file
// is never written non-atomically. `fill` and `publish` are the seams the vectors
// inject failures and observations through; production takes the defaults.
//
// K7 to K9, a stale create temp, are in AtomicKeyCreateTests+StaleTemps.swift.
//
// Fenced behind MOOTX01_HARNESS_KEYFILE, as the key-custody API is. Run with the trait:
//
//   make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]AtomicKeyCreateTests/"
//
// Test writes stay under fresh CustodyScratch UUID roots in $TMPDIR (R-317).

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// The errnos that say the key directory cannot hold a hard link; K6 injects each
/// as the publish failure. A subset of `PublishInjectedErrno`, so not `allCases`.
private let linkUnsupportedErrnos: [PublishInjectedErrno] = [.eperm, .exdev, .enotsup, .eopnotsupp]

/// The real publish step: a hard link from `temp` to `final`. Returns 0 or errno.
private func linkPublish(_ temp: String, _ final: String) -> Int32 {
    linkat(AT_FDCWD, temp, AT_FDCWD, final, 0) == 0 ? 0 : errno
}

/// True when `name` has the shape of a create staging temp.
private func isCreateTemp(_ name: String) -> Bool {
    name.wholeMatch(of: #/\.db\.key\.create-[0-9a-f]{16}/#) != nil
}

/// The entries K5 plants at `db.key` from inside `publish`, just before the link.
enum CreateRaceOccupant: CaseIterable, CustomTestStringConvertible {
    case regularFile, danglingLink, directory
    var testDescription: String {
        switch self {
        case .regularFile: return "regular file"
        case .danglingLink: return "symbolic link"
        case .directory: return "directory"
        }
    }
}

@Suite("Atomic key create (K1-K9)")
struct AtomicKeyCreateTests {

    /// K1: a fresh create leaves exactly one entry, `db.key`: owner-only, 32 bytes,
    /// the returned key.
    @Test("K1 create leaves only the key file, owner-only")
    func createLeavesOnlyTheKeyFileOwnerOnly() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = try Migrator.createInstallKey(inDirectory: s.keyDir, backup: s.backup)
        #expect(try entryNames(s.keyDir) == ["db.key"])
        #expect(mode(s.keyURL) == 0o600)
        let bytes = try Data(contentsOf: s.keyURL)
        #expect(bytes.count == 32)
        #expect(bytes == key)
    }

    /// K2: the key is staged in a private temp in the key directory, complete,
    /// before `db.key` exists; the publish then makes `db.key` and the temp goes.
    @Test("K2 create stages a private temp before publish")
    func createStagesAPrivateTempBeforePublish() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let key = randomKey()
        var observed: String?

        try Migrator.createKeyFile(
            key, inDirectory: s.keyDir,
            publish: { temp, final in
                observed = temp
                let url = URL(fileURLWithPath: temp)
                #expect(url.deletingLastPathComponent().path == s.keyDir.path,
                        "the temp is in the key directory")
                #expect(isCreateTemp(url.lastPathComponent),
                        "temp name \(url.lastPathComponent) is .db.key.create-<16 hex>")
                #expect(mode(url) == 0o600)
                #expect((try? Data(contentsOf: url)) == key, "the temp holds the whole key")
                #expect(!entryExists(s.keyURL), "db.key is absent before publish")
                #expect(final == s.keyURL.path)
                return linkPublish(temp, final)
            })

        try #require(observed != nil, "publish was never called")
        #expect(try entryNames(s.keyDir) == ["db.key"])
        #expect(try Data(contentsOf: s.keyURL) == key)
        #expect(mode(s.keyURL) == 0o600)
    }

    /// K3: a staging write that fails part way leaves neither a key file nor a temp.
    @Test("K3 create staging failure leaves no key and no temp")
    func createStagingFailureLeavesNoKeyAndNoTemp() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let expected = MigrationError.installKeyUnavailable(
            path: s.keyURL.path, detail: "create: \(Migrator.osErrorText(code: EIO))")

        #expect(throws: expected) {
            try Migrator.createKeyFile(
                randomKey(), inDirectory: s.keyDir,
                fill: { fd, bytes in
                    // Five bytes reach the file, then the fill fails. It owns fd.
                    let written = bytes.prefix(5).withUnsafeBytes { raw in
                        write(fd, raw.baseAddress!, 5)
                    }
                    #expect(written == 5)
                    close(fd)
                    return EIO
                })
        }
        #expect(try entryNames(s.keyDir) == [], "no db.key and no temp")
    }

    /// C1 create twin: the production fill stages the create temp, and its close
    /// step reports EIO. The create is `installKeyUnavailable` at the key path with
    /// the `create:` detail, publish never runs, and neither db.key nor a
    /// `.db.key.create-*` temp remains.
    @Test("C1 create: a close error on the key create staging temp is reported; no key, no temp")
    func createStagingCloseErrorLeavesNoKeyAndNoTemp() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let expected = MigrationError.installKeyUnavailable(
            path: s.keyURL.path, detail: "create: \(Migrator.osErrorText(code: EIO))")
        var publishCalled = false

        #expect(throws: expected) {
            try Migrator.createKeyFile(
                randomKey(), inDirectory: s.keyDir,
                fill: { fd, b in Migrator.fillTemp(fd, b, close: closeThenReportEIO) },
                publish: { _, _ in
                    publishCalled = true
                    return 0
                })
        }

        #expect(!publishCalled, "a failed staging never publishes")
        #expect(!entryExists(s.keyURL), "no db.key")
        #expect(try entryNames(s.keyDir).filter(isCreateTemp) == [], "no create temp remains")
        #expect(try entryNames(s.keyDir) == [])
    }

    /// K4: a publish that fails leaves neither a key file nor a temp.
    @Test("K4 create publish failure leaves no key and no temp")
    func createPublishFailureLeavesNoKeyAndNoTemp() throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let expected = MigrationError.installKeyUnavailable(
            path: s.keyURL.path, detail: "create: \(Migrator.osErrorText(code: EIO))")
        var called = false

        #expect(throws: expected) {
            try Migrator.createKeyFile(
                randomKey(), inDirectory: s.keyDir,
                publish: { _, _ in
                    called = true
                    return EIO
                })
        }
        #expect(called, "publish was called")
        #expect(try entryNames(s.keyDir) == [], "no db.key and no temp")
    }

    /// K5: an entry that appears at `db.key` between staging and publish is
    /// classified and left untouched; the temp is removed.
    @Test("K5 create refuses an entry that appears before publish",
          arguments: CreateRaceOccupant.allCases)
    func createRefusesAnEntryThatAppearsBeforePublish(_ occupant: CreateRaceOccupant) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let old = Data("old".utf8)
        let nowhere = s.root.appendingPathComponent("nowhere")
        let expected: MigrationError
        switch occupant {
        case .regularFile: expected = .installKeyExists(path: s.keyURL.path)
        case .danglingLink: expected = .installKeyPathOccupied(path: s.keyURL.path, kind: "symbolic link")
        case .directory: expected = .installKeyPathOccupied(path: s.keyURL.path, kind: "directory")
        }

        #expect(throws: expected) {
            try Migrator.createKeyFile(
                randomKey(), inDirectory: s.keyDir,
                publish: { temp, final in
                    switch occupant {
                    case .regularFile:
                        #expect((try? old.write(to: s.keyURL)) != nil, "plant a file at db.key")
                    case .danglingLink:
                        #expect(symlink(nowhere.path, final) == 0, "plant a link at db.key")
                    case .directory:
                        #expect(mkdir(final, 0o700) == 0, "plant a directory at db.key")
                    }
                    return linkPublish(temp, final)
                })
        }

        switch occupant {
        case .regularFile:
            #expect(entryFileType(s.keyURL) == S_IFREG)
            #expect(try Data(contentsOf: s.keyURL) == old, "the file keeps its bytes")
        case .danglingLink:
            #expect(entryFileType(s.keyURL) == S_IFLNK)
            #expect(try FileManager.default.destinationOfSymbolicLink(atPath: s.keyURL.path)
                == nowhere.path, "the link still points where it did")
            #expect(!entryExists(nowhere), "the link target was not created")
        case .directory:
            #expect(entryFileType(s.keyURL) == S_IFDIR)
        }
        #expect(try entryNames(s.keyDir).filter { $0.hasPrefix(".db.key.create-") } == [],
                "no create temp remains")
    }

    /// K6: when the key directory cannot hold a hard link, the create refuses at
    /// the key path with the pinned phrase over the OS text of the errno, and
    /// leaves neither a key file nor a temp.
    @Test("K6 create refuses when the key directory cannot hold a hard link",
          arguments: linkUnsupportedErrnos)
    func createRefusesWhenTheKeyDirectoryCannotHoldAHardLink(_ injected: PublishInjectedErrno) throws {
        let s = try CustodyScratch(); defer { s.cleanUp() }
        let expected = MigrationError.installKeyUnavailable(
            path: s.keyURL.path,
            detail: Migrator.InstallKeyPhrase.keyLinksUnsupported(
                Migrator.osErrorText(code: injected.code)))

        #expect(throws: expected) {
            try Migrator.createKeyFile(
                randomKey(), inDirectory: s.keyDir,
                publish: { _, _ in injected.code })
        }
        #expect(try entryNames(s.keyDir) == [], "no db.key and no temp")
    }

    /// K6: the link-unsupported phrase is pinned byte for byte; the Rust port
    /// carries the same text.
    @Test("K6 the key-links-unsupported phrase is pinned")
    func keyLinksUnsupportedPhraseIsPinned() {
        #expect(Migrator.InstallKeyPhrase.keyLinksUnsupported("X")
            == "the key directory cannot hold a hard link, which the atomic key write needs: X")
    }
}

#endif
