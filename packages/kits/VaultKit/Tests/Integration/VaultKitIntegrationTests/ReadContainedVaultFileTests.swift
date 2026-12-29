import Darwin
import Foundation
import Testing
@testable import VaultKit

/// Swift twin of `rust/tests/integration/read_contained_vault_file.rs`.
/// The socket setup and distinct filesystem race fixtures make this file longer than 150 lines.
/// The vault sits under `/tmp`, not the temp folder, because a unix socket path is limited to about 104 bytes.
@Suite final class ReadContainedVaultFileTests {
    let fm = FileManager.default
    let root: URL
    let vault: URL

    init() throws {
        root = URL(fileURLWithPath: "/tmp", isDirectory: true).appendingPathComponent("vkr-\(UUID())")
        vault = root.appendingPathComponent("vault")
        try fm.createDirectory(at: vault, withIntermediateDirectories: true)
    }

    deinit { try? fm.removeItem(at: root) }

    @Test func testRegularFileInsideVaultReturnsItsText() throws {
        let wing = vault.appendingPathComponent("Wing")
        try fm.createDirectory(at: wing, withIntermediateDirectories: true)
        try "body text".write(to: wing.appendingPathComponent("note.md"), atomically: true, encoding: .utf8)
        #expect(try readContainedVaultFile("Wing/note.md", under: vault) == "body text")
    }

    @Test func testTraversalIsRefused() throws {
        do {
            _ = try readContainedVaultFile("../note.md", under: vault)
            Issue.record("Expected an adapter error")
        } catch VaultKitError.adapterError { } catch {
            Issue.record("Expected an adapter error, got \(error)")
        }
    }

    @Test func testSymlinkAtTargetIsRefused() throws {
        let outside = root.appendingPathComponent("outside.md")
        try "outside".write(to: outside, atomically: true, encoding: .utf8)
        try fm.createSymbolicLink(at: vault.appendingPathComponent("note.md"), withDestinationURL: outside)
        #expect(throws: VaultKitError.adapterError("vault export path targets a symbolic link")) {
            try readContainedVaultFile("note.md", under: vault)
        }
    }

    @Test func testFolderLinkBeforeCombiningMarkNameIsRefused() throws {
        let outside = root.appendingPathComponent("outside", isDirectory: true)
        try fm.createDirectory(at: outside, withIntermediateDirectories: true)
        try "outside".write(to: outside.appendingPathComponent("\u{301}b.md"), atomically: true, encoding: .utf8)
        try fm.createSymbolicLink(at: vault.appendingPathComponent("a"), withDestinationURL: outside)
        #expect(throws: VaultKitError.adapterError(
            "vault export path resolves outside the vault root after symlink expansion"
        )) {
            try readContainedVaultFile("a/\u{301}b.md", under: vault)
        }
    }

    @Test func testDirectoryAtTargetIsRefused() throws {
        try fm.createDirectory(at: vault.appendingPathComponent("note.md"), withIntermediateDirectories: true)
        do {
            _ = try readContainedVaultFile("note.md", under: vault)
            Issue.record("Expected an adapter error")
        } catch VaultKitError.adapterError { } catch {
            Issue.record("Expected an adapter error, got \(error)")
        }
    }

    @Test func testMissingFileGivesIoError() throws {
        do {
            _ = try readContainedVaultFile("absent.md", under: vault)
            Issue.record("Expected a missing-file Cocoa error")
        } catch let error as CocoaError {
            #expect(error.code == .fileReadNoSuchFile)
        } catch {
            Issue.record("Expected a missing-file Cocoa error, got \(error)")
        }
    }

    @Test func testDanglingSymlinkAtTargetIsRefused() throws {
        try fm.createSymbolicLink(at: vault.appendingPathComponent("note.md"),
                                  withDestinationURL: root.appendingPathComponent("missing.md"))
        #expect(throws: VaultKitError.adapterError("vault export path targets a symbolic link")) {
            try readContainedVaultFile("note.md", under: vault)
        }
    }

    @Test func testLinkSwappedInAfterOpenIsRefused() throws {
        let note = vault.appendingPathComponent("note.md")
        let outside = root.appendingPathComponent("outside.md")
        try "inside".write(to: note, atomically: true, encoding: .utf8)
        try "outside".write(to: outside, atomically: true, encoding: .utf8)
        var hookCalled = false
        #expect(throws: VaultKitError.adapterError(
            "vault export path resolves outside the vault root after symlink expansion"
        )) {
            try readContainedVaultFile("note.md", under: vault) { url in
                hookCalled = true
                #expect(url == note)
                do {
                    try fm.removeItem(at: note)
                    try fm.createSymbolicLink(at: note, withDestinationURL: outside)
                } catch { Issue.record("Could not swap target: \(error)") }
            }
        }
        #expect(hookCalled)
    }

    @Test func testFileReplacedAfterOpenIsRefused() throws {
        let note = vault.appendingPathComponent("note.md")
        let other = vault.appendingPathComponent("other.md")
        try "first".write(to: note, atomically: true, encoding: .utf8)
        try "second".write(to: other, atomically: true, encoding: .utf8)
        var hookCalled = false
        #expect(throws: VaultKitError.adapterError("vault export path changed while it was opened")) {
            try readContainedVaultFile("note.md", under: vault) { url in
                hookCalled = true
                #expect(url == note)
                #expect(rename(other.path, note.path) == 0)
            }
        }
        #expect(hookCalled)
    }

    @Test func testFileRemovedAfterOpenIsRefused() throws {
        let note = vault.appendingPathComponent("note.md")
        try "first".write(to: note, atomically: true, encoding: .utf8)
        var hookCalled = false
        #expect(throws: VaultKitError.adapterError("vault export path changed while it was opened")) {
            try readContainedVaultFile("note.md", under: vault) { url in
                hookCalled = true
                #expect(url == note)
                do { try fm.removeItem(at: note) }
                catch { Issue.record("Could not remove target: \(error)") }
            }
        }
        #expect(hookCalled)
    }

    @Test func testSocketAtTargetIsRefused() throws {
        let fd = try bindSocket(at: vault.appendingPathComponent("note.md"))
        defer { close(fd) }
        #expect(throws: VaultKitError.adapterError("vault export path targets a non-regular file")) {
            try readContainedVaultFile("note.md", under: vault)
        }
    }

}

private func bindSocket(at url: URL) throws -> Int32 {
    let fd = socket(AF_UNIX, SOCK_STREAM, 0)
    try #require(fd >= 0, "Could not create socket: \(errno)")
    var bound = false
    defer { if !bound { close(fd) } }
    var address = sockaddr_un()
    address.sun_len = UInt8(MemoryLayout<sockaddr_un>.size)
    address.sun_family = sa_family_t(AF_UNIX)
    let path = url.path.utf8CString
    try #require(path.count <= MemoryLayout.size(ofValue: address.sun_path))
    withUnsafeMutableBytes(of: &address.sun_path) { destination in
        path.withUnsafeBytes { destination.copyBytes(from: $0) }
    }
    let result = withUnsafePointer(to: &address) {
        $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
            bind(fd, $0, socklen_t(MemoryLayout<sockaddr_un>.size))
        }
    }
    try #require(result == 0, "Could not bind socket: \(errno)")
    bound = true
    return fd
}
