// ManifestPathScalarTests.swift: the vault manifest path guard decided per Unicode scalar.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import AriaMCPTestSupport
@testable import AriaMCP

@Suite("Vault manifest path guard is decided per Unicode scalar")
struct ManifestPathScalarTests {

    private func refuses(_ rel: String) -> Bool {
        let vault = FileManager.default.temporaryDirectory
            .appendingPathComponent("scalar-guard-\(UUID().uuidString)", isDirectory: true)
        do {
            _ = try VaultTools.exportStamps(vaultURL: vault, writtenPaths: [rel])
            return false
        } catch {
            return "\(error)".contains("escapes the vault root")
        }
    }

    @Test("a traversal whose slash carries a combining mark is refused, as Rust refuses it")
    func traversalBehindCombiningMark() {
        #expect(refuses("../\(combining)x"))
    }

    @Test("an absolute path and a backslash that carry a combining mark are refused")
    func absoluteAndBackslashBehindCombiningMark() {
        #expect(refuses("/\(combining)abs"))
        #expect(refuses("a\\\(combining)b"))
    }

    @Test("plain traversal, absolute, backslash and empty components stay refused")
    func plainRefusals() {
        #expect(refuses("../x"))
        #expect(refuses("/abs"))
        #expect(refuses("a\\b"))
        #expect(refuses("a//b"))
        #expect(refuses("a/./b"))
    }

    @Test("an ordinary nested path is accepted and stamped, not refused")
    func nestedPathAccepted() throws {
        let fm = FileManager.default
        let vault = fm.temporaryDirectory
            .appendingPathComponent("scalar-accept-\(UUID().uuidString)", isDirectory: true)
        try fm.createDirectory(
            at: vault.appendingPathComponent("notes", isDirectory: true),
            withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: vault) }
        try "# note".write(
            to: vault.appendingPathComponent("notes/a.md"), atomically: true, encoding: .utf8)
        let stamps = try VaultTools.exportStamps(
            vaultURL: vault, writtenPaths: ["notes/a.md"])
        #expect(stamps.keys.sorted() == ["notes/a.md"])
    }
}
