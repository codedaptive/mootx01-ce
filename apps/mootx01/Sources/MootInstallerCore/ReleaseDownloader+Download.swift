// ReleaseDownloader+Download.swift
//
// Downloads, verifies and extracts the platform release asset.

import Foundation
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif

extension ReleaseDownloader {
    /// Downloads the platform asset for `tag`, verifies SHA-256, verifies the
    /// detached minisign signature for `checksums.txt` on every platform,
    /// extracts the binary, and returns a URL pointing to the extracted
    /// `mootx01` binary.
    ///
    /// The asset name is `mootx01-{tag}-{os}-{arch}.tar.gz`.
    /// The checksum file `checksums.txt` is downloaded from the same release base,
    /// authenticated against the embedded Ed25519 minisign public key, and
    /// verified against the tarball using CryptoKit.SHA256.
    /// Extraction uses `/usr/bin/tar -xzf`.
    ///
    /// Ordering is the security contract: signature verification is a
    /// hard, fail-closed gate — a failed or error-state verification throws
    /// BEFORE any archive member is listed, extracted, or made runnable, so no
    /// caller can obtain an unverified binary from this function.
    ///
    /// - Parameter tag: raw GitHub tag string (e.g. "v1.0.0") from `latestTag()`.
    /// - Returns: URL of the extracted binary inside a temporary directory.
    public func download(tag: String) async throws -> URL {
        let platformOS   = currentPlatformOS()
        let platformArch = currentPlatformArch()
        let tarball  = "mootx01-\(tag)-\(platformOS)-\(platformArch).tar.gz"
        let base     = "https://github.com/\(repo)/releases/download/\(tag)"

        // Isolated temp directory per tag to avoid collisions across invocations.
        let tmpDir = FileManager.default.temporaryDirectory
            .appendingPathComponent("mootx01-upgrade-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: tmpDir, withIntermediateDirectories: true)

        let tarballURL   = tmpDir.appendingPathComponent(tarball)
        let checksumsURL = tmpDir.appendingPathComponent("checksums.txt")
        let minisigURL   = tmpDir.appendingPathComponent("checksums.txt.minisig")

        // Download asset and checksums file.
        let assetURL = URL(string: "\(base)/\(tarball)")!
        let (assetData, _) = try await fetchData(assetURL)
        try assetData.write(to: tarballURL)

        let csURL = URL(string: "\(base)/checksums.txt")!
        let (csData, _) = try await fetchData(csURL)
        try csData.write(to: checksumsURL)

        // Verify SHA-256 before extraction — abort on mismatch without touching
        // the install path.
        try verifySHA256(tarballURL: tarballURL, checksumsURL: checksumsURL, tarball: tarball)

        // Authenticate checksums.txt against the bundled Ed25519 trust root before
        // extracting or installing anything. Without this, an attacker who can
        // tamper with release assets can ship a malicious tarball plus a matching
        // unauthenticated checksums.txt and satisfy the SHA-256 check. This runs
        // on EVERY platform: the macOS release binaries are not
        // codesigned, so Gatekeeper cannot substitute for this gate, and the
        // upgrade path executes the new binary before any quarantine assessment
        // could occur. Fail closed — a missing .minisig, a missing minisign
        // tool, or a bad signature all abort here, before extraction.
        let sigURL = URL(string: "\(base)/checksums.txt.minisig")!
        let (sigData, _) = try await fetchData(sigURL)
        try sigData.write(to: minisigURL)
        try verifySignature(checksumsURL, minisigURL)

        try Self.validateTarballMembers(tarballURL: tarballURL)
        try Self.validateTarballLinks(tarballURL: tarballURL)

        // Extract: binary lives at tmpDir/mootx01 after the tarball is unpacked.
        let tar = Process()
        tar.executableURL = URL(fileURLWithPath: "/usr/bin/tar")
        tar.arguments = ["-xzf", tarballURL.path, "-C", tmpDir.path]
        try tar.run()
        tar.waitUntilExitByPolling()
        guard tar.terminationStatus == 0 else {
            throw UpgradeError.extractionFailed("tar exited with status \(tar.terminationStatus)")
        }

        let binaryURL = tmpDir.appendingPathComponent("mootx01")
        guard FileManager.default.fileExists(atPath: binaryURL.path) else {
            throw UpgradeError.extractionFailed("mootx01 binary not found in extracted archive at \(binaryURL.path)")
        }
        return binaryURL
    }

    /// Verify that the SHA-256 of `tarballURL` matches the entry for `tarball` in
    /// `checksumsURL`. File format mirrors `shasum -a 256` output:
    ///   `<hex>  <filename>`
    private func verifySHA256(tarballURL: URL, checksumsURL: URL, tarball: String) throws {
        let actualHex = try Self.sha256Hex(fileURL: tarballURL)

        let checksumText = try String(contentsOf: checksumsURL, encoding: .utf8)
        let lines = checksumText.components(separatedBy: .newlines)

        guard let matchingLine = lines.first(where: { $0.contains(tarball) }),
              let expected = matchingLine.split(separator: " ", maxSplits: 1).first.map(String.init)
        else {
            throw UpgradeError.checksumMismatch("no checksum entry found for \(tarball) in checksums.txt")
        }

        guard actualHex.lowercased() == expected.lowercased() else {
            throw UpgradeError.checksumMismatch(
                "SHA-256 mismatch for \(tarball)\n  expected: \(expected)\n  actual:   \(actualHex)"
            )
        }
    }

    /// Platform OS token used in release asset names: "macos" or "linux".
    private func currentPlatformOS() -> String {
        #if os(macOS)
        return "macos"
        #else
        return "linux"
        #endif
    }

    /// Platform arch token used in release asset names: "arm64" or "x86_64".
    private func currentPlatformArch() -> String {
        #if arch(arm64)
        return "arm64"
        #else
        return "x86_64"
        #endif
    }
}
