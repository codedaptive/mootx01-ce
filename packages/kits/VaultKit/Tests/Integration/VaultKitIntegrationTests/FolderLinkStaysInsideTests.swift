import Darwin
import Foundation
import Testing
@testable import VaultKit

/// Swift twin of `rust/tests/integration/folder_link_stays_inside.rs`.
@Suite final class FolderLinkStaysInsideTests {
    let fm = FileManager.default
    let root: URL
    let vault: URL
    let outside: URL

    init() throws {
        root = FileManager.default.temporaryDirectory.appendingPathComponent("vaultkit-folder-link-\(UUID())")
        vault = root.appendingPathComponent("vault")
        outside = root.appendingPathComponent("outside")
        try fm.createDirectory(at: vault.appendingPathComponent("real"), withIntermediateDirectories: true)
        try fm.createDirectory(at: outside, withIntermediateDirectories: true)
        try "inside".write(to: vault.appendingPathComponent("real/note.md"), atomically: true, encoding: .utf8)
        try "OUTSIDE-SECRET".write(to: outside.appendingPathComponent("note.md"), atomically: true, encoding: .utf8)
    }

    deinit { try? fm.removeItem(at: root) }

    @Test(arguments: [
        (target: "../\u{301}x", throughLink: false),
        (target: "sub/\u{301}x", throughLink: true),
    ])
    func combiningMarkTargetLeavingTheVaultIsOutside(testCase: (target: String, throughLink: Bool)) throws {
        let folder = (testCase.throughLink ? outside : root).appendingPathComponent("\u{301}x")
        try fm.createDirectory(at: folder, withIntermediateDirectories: true)
        try "OUTSIDE-SECRET".write(to: folder.appendingPathComponent("note.md"), atomically: true, encoding: .utf8)
        if testCase.throughLink {
            try fm.createSymbolicLink(atPath: vault.appendingPathComponent("sub").path, withDestinationPath: "../outside")
        }
        try fm.createSymbolicLink(atPath: vault.appendingPathComponent("a").path, withDestinationPath: testCase.target)
        #expect(throws: VaultKitError.adapterError(
            "vault export path resolves outside the vault root after symlink expansion"
        )) {
            try readContainedVaultFile("a/note.md", under: vault)
        }
    }

    enum FolderLink: CaseIterable, Sendable {
        case absoluteInside, relativeInsideNested, absoluteRealpathInside, vaultRoot
        case absoluteOutside, relativeOutside, chainedOutside, danglingInside
        case nonUTF8Target, byteOrderMarkTarget
    }

    @Test(arguments: FolderLink.allCases)
    func containedReadRefusesFolderLink(_ link: FolderLink) throws {
        let linkPath: String
        let target: String?
        let readPath: String
        let expected: String
        let inside = "path contains a folder link"
        let outsideText = "vault export path resolves outside the vault root after symlink expansion"

        switch link {
        case .absoluteInside:
            (linkPath, target, readPath, expected) = ("link", vault.appendingPathComponent("real").path, "link/note.md", inside)
        case .relativeInsideNested:
            try fm.createDirectory(at: vault.appendingPathComponent("sub"), withIntermediateDirectories: true)
            (linkPath, target, readPath, expected) = ("sub/link", "../real", "sub/link/note.md", inside)
        case .absoluteRealpathInside:
            let resolved = try #require(realpath(vault.path, nil))
            defer { free(resolved) }
            (linkPath, target, readPath, expected) = ("link", String(cString: resolved) + "/real", "link/note.md", inside)
        case .vaultRoot:
            try "inside".write(to: vault.appendingPathComponent("note.md"), atomically: true, encoding: .utf8)
            (linkPath, target, readPath, expected) = ("link", ".", "link/note.md", inside)
        case .absoluteOutside:
            (linkPath, target, readPath, expected) = ("link", outside.path, "link/note.md", outsideText)
        case .relativeOutside:
            (linkPath, target, readPath, expected) = ("link", "../outside", "link/note.md", outsideText)
        case .chainedOutside:
            try fm.createSymbolicLink(atPath: vault.appendingPathComponent("hop").path, withDestinationPath: outside.path)
            (linkPath, target, readPath, expected) = ("link", "hop", "link/note.md", outsideText)
        case .danglingInside:
            (linkPath, target, readPath, expected) = ("link", "missing", "link/note.md", outsideText)
        case .nonUTF8Target:
            let replacementFolder = vault.appendingPathComponent("real\u{FFFD}")
            try fm.createDirectory(at: replacementFolder, withIntermediateDirectories: true)
            try "inside".write(to: replacementFolder.appendingPathComponent("note.md"), atomically: true, encoding: .utf8)
            let bytes: [CChar] = [114, 101, 97, 108, -1, 0]
            let result = try bytes.withUnsafeBufferPointer { buffer in
                symlink(try #require(buffer.baseAddress), vault.appendingPathComponent("link").path)
            }
            let linkErrno = errno
            try #require(result == 0, "symlink failed with errno \(linkErrno)")
            (linkPath, target, readPath, expected) = ("link", nil, "link/note.md", outsideText)
        case .byteOrderMarkTarget:
            (linkPath, target, readPath, expected) = ("link", "\u{FEFF}real", "link/note.md", outsideText)
        }

        if let target {
            try fm.createSymbolicLink(atPath: vault.appendingPathComponent(linkPath).path, withDestinationPath: target)
        }
        #expect(throws: VaultKitError.adapterError(expected)) {
            try readContainedVaultFile(readPath, under: vault)
        }
    }
}
