import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Eligibility, root injection, hygiene, self-report identity

@Suite("Filesystem hygiene (Perkins P3)")
struct SecureFilesTests {

    @Test("a symlinked state file is refused")
    func symlinkRefused() throws {
        let scratch = ScratchDirectory()
        let real = scratch.url.appendingPathComponent("real")
        try Data("x".utf8).write(to: real)
        let link = scratch.url.appendingPathComponent("link")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: real)
        #expect(throws: DaemonProviderError.hygieneViolation(.symlink)) {
            _ = try SecureFiles.openValidated(link, flags: O_RDONLY, create: false)
        }
    }

    @Test("a multi-link file is refused")
    func hardLinkRefused() throws {
        let scratch = ScratchDirectory()
        let original = scratch.url.appendingPathComponent("original")
        try Data("x".utf8).write(to: original)
        let alias = scratch.url.appendingPathComponent("alias")
        try FileManager.default.linkItem(at: original, to: alias)
        #expect(throws: DaemonProviderError.hygieneViolation(.hardLink)) {
            _ = try SecureFiles.openValidated(original, flags: O_RDONLY, create: false)
        }
    }

    @Test("a group-writable parent directory is refused")
    func permissiveParentRefused() throws {
        let scratch = ScratchDirectory()
        let parent = scratch.url.appendingPathComponent("loose", isDirectory: true)
        try FileManager.default.createDirectory(at: parent, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o720])
        let file = parent.appendingPathComponent("state")
        #expect(throws: DaemonProviderError.hygieneViolation(.permissiveMode)) {
            _ = try SecureFiles.openValidated(file, flags: O_RDWR, create: true)
        }
    }

    @Test("a missing file without create is refused as unopenable")
    func missingRefused() throws {
        let scratch = ScratchDirectory()
        #expect(throws: DaemonProviderError.hygieneViolation(.unopenable)) {
            _ = try SecureFiles.openValidated(scratch.url.appendingPathComponent("absent"), flags: O_RDONLY, create: false)
        }
    }

    @Test("a healthy create round-trips and the descriptor is a validated regular file")
    func healthyCreate() throws {
        let scratch = ScratchDirectory()
        let file = scratch.url.appendingPathComponent("state")
        let fd = try SecureFiles.openValidated(file, flags: O_RDWR, create: true)
        defer { close(fd) }
        #expect(fd >= 0)
        var status = stat()
        #expect(fstat(fd, &status) == 0)
        #expect((status.st_mode & S_IFMT) == S_IFREG)
        #expect(status.st_nlink == 1)
        #expect(status.st_mode & 0o077 == 0)
    }

    @Test("ensureProviderDirectory creates an owner-only chain")
    func ensureDirectoryOwnerOnly() throws {
        let scratch = ScratchDirectory()
        let dir = scratch.url.appendingPathComponent("a/b/provider", isDirectory: true)
        try SecureFiles.ensureProviderDirectory(dir)
        var status = stat()
        #expect(stat(dir.path, &status) == 0)
        #expect((status.st_mode & S_IFMT) == S_IFDIR)
        #expect(status.st_mode & 0o077 == 0)
        #expect(status.st_uid == geteuid())
    }

    @Test("atomicReplace lands either the old or the new bytes, and fsyncs")
    func atomicReplace() throws {
        let scratch = ScratchDirectory()
        let file = scratch.url.appendingPathComponent("record")
        try SecureFiles.atomicReplace(Data("one".utf8), at: file)
        #expect(try Data(contentsOf: file) == Data("one".utf8))
        try SecureFiles.atomicReplace(Data("two".utf8), at: file)
        #expect(try Data(contentsOf: file) == Data("two".utf8))
        // No temp sibling survives a completed replace.
        let siblings = try FileManager.default.contentsOfDirectory(atPath: scratch.url.path)
        #expect(siblings == ["record"])
    }
}
