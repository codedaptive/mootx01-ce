// ReleaseDownloaderTests+StageMinisignPublicKey.swift
//
// ReleaseDownloader.stageMinisignPublicKey (K-332 tempfile).

import Foundation
import Testing
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif
@testable import MootInstallerCore

// MARK: - Staged minisign key fixtures (K-332 tempfile)

/// The embedded minisign public key, pinned byte for byte. The production
/// constant is file-private, so the staging tests compare against this copy:
/// a drift in the staged bytes, or in this pin, fails the staging tests.
private let embeddedMinisignPublicKey = """
untrusted comment: minisign public key BC4D1E6ABCB5B788
RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12
"""

/// The file type of the item at `url`, read without following a symlink.
private func stagedItemType(at url: URL) -> FileAttributeType? {
    (try? FileManager.default.attributesOfItem(atPath: url.path))?[.type] as? FileAttributeType
}

/// The POSIX permission bits of the item at `url`, or nil when none are reported.
private func stagedPermissionBits(at url: URL) throws -> Int? {
    let attributes = try FileManager.default.attributesOfItem(atPath: url.path)
    return (attributes[.posixPermissions] as? NSNumber)?.intValue
}

extension ReleaseDownloaderTests {
    // MARK: stageMinisignPublicKey (K-332 tempfile)

    /// A file planted at the staging path must stop the stage. The verifier may
    /// not replace an attacker-chosen file, and the planted bytes survive.
    @Test func stageMinisignPublicKeyRefusesAPlantedFile() throws {
        let scratch = try makeVerifyScratch()
        defer { try? FileManager.default.removeItem(at: scratch.dir) }
        let url = scratch.dir.appendingPathComponent("mootx01-minisign-pub-planted.pub")
        try Data("planted".utf8).write(to: url)
        try FileManager.default.setAttributes([.posixPermissions: 0o666], ofItemAtPath: url.path)

        do {
            try ReleaseDownloader.stageMinisignPublicKey(at: url)
            Issue.record("stageMinisignPublicKey must refuse a file planted at the staging path")
        } catch UpgradeError.signatureVerificationFailed(let msg) {
            let prefix = "could not stage minisign public key"
            #expect(msg.hasPrefix(prefix))
            #expect(msg.count > prefix.count, "the staging failure must include native error detail")
        }
        #expect(FileManager.default.fileExists(atPath: url.path),
            "the planted file must still exist after the refusal")
        let text = try String(contentsOf: url, encoding: .utf8)
        #expect(text == "planted",
            "the planted bytes must survive the refusal, untouched")
    }

    /// A symlink planted at the staging path must be neither followed nor
    /// replaced. The stage refuses, the link's target keeps its bytes, and the
    /// link itself stays a link.
    @Test func stageMinisignPublicKeyRefusesAPlantedSymlink() throws {
        let scratch = try makeVerifyScratch()
        defer { try? FileManager.default.removeItem(at: scratch.dir) }
        let target = scratch.dir.appendingPathComponent("target")
        try Data("target".utf8).write(to: target)
        let url = scratch.dir.appendingPathComponent("mootx01-minisign-pub-link.pub")
        try FileManager.default.createSymbolicLink(at: url, withDestinationURL: target)

        do {
            try ReleaseDownloader.stageMinisignPublicKey(at: url)
            Issue.record("stageMinisignPublicKey must refuse a symlink planted at the staging path")
        } catch UpgradeError.signatureVerificationFailed(let msg) {
            let prefix = "could not stage minisign public key"
            #expect(msg.hasPrefix(prefix))
            #expect(msg.count > prefix.count, "the staging failure must include native error detail")
        }
        let targetText = try String(contentsOf: target, encoding: .utf8)
        #expect(targetText == "target",
            "the symlink's target must keep its bytes")
        #expect(stagedItemType(at: url) == FileAttributeType.typeSymbolicLink,
            "the planted symlink must still be a symlink, not replaced by a regular file")
    }

    /// A fresh stage yields a 0600 file holding exactly the embedded key, with
    /// no group or world read on the staged copy of the trust root.
    @Test func stageMinisignPublicKeyCreates0600WithTheExactKey() throws {
        let scratch = try makeVerifyScratch()
        defer { try? FileManager.default.removeItem(at: scratch.dir) }
        let url = scratch.dir.appendingPathComponent("mootx01-minisign-pub-fresh.pub")

        try ReleaseDownloader.stageMinisignPublicKey(at: url)

        let bits = try stagedPermissionBits(at: url)
        #expect(bits == 0o600, "the staged key must be mode 0600, saw \(String(describing: bits))")
        let staged = try String(contentsOf: url, encoding: .utf8)
        #expect(staged == embeddedMinisignPublicKey,
            "the staged key must be exactly the embedded public key")
    }
}
