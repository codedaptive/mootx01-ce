// ReleaseDownloader.swift
//
// Online upgrade path for `mootx01 upgrade`: fetch the latest GitHub
// release tag, download the platform asset, verify SHA-256 via CryptoKit,
// authenticate checksums.txt with minisign on EVERY platform, extract the
// binary, and delegate placement to Installer.placeBinary.
//
// The minisign Ed25519 signature is the sole artifact-authentication gate
// on all platforms, macOS included. The release tarball binaries
// carry no Developer ID signature and no notarization ticket, so Gatekeeper
// cannot authenticate them; checksums.txt is fetched from the same origin
// as the tarball, so the SHA-256 check alone authenticates nothing against
// a compromised or MITMed release endpoint. No downloaded artifact leaves
// download() until the signature over checksums.txt verifies.
//
// Repo slug is "codedaptive/mootx01-ee".
// Asset naming must match the name install.sh builds: mootx01-{tag}-{os}-{arch}.tar.gz,
// where {tag} is the raw GitHub tag (e.g. "v1.0.0") and {os}/{arch} are lowercase ("macos"/"linux", "arm64"/"x86_64").

import CryptoKit
import Foundation
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif

// MARK: - ReleaseDownloader

/// Downloads, verifies, and places a new mootx01 binary from a GitHub release.
///
/// The network fetch function is injectable for unit testing; production
/// callers use the default `URLSession.shared`-backed initializer.
public struct ReleaseDownloader: Sendable {

    /// GitHub repository slug, e.g. "codedaptive/mootx01-ee".
    public let repo: String

    /// Currently installed semver string, e.g. "1.0.0" (no leading v).
    public let currentVersion: String

    // Async data-fetch function injected for tests; defaults to URLSession.shared.
    let fetchData: @Sendable (URL) async throws -> (Data, URLResponse)

    // Signature-verification hook injected for tests; defaults to the real
    // minisign subprocess check. Injectable for the same reason as fetchData:
    // the verify-before-extract ordering tests must drive download() through
    // pass, fail, and tool-error verification outcomes without requiring the
    // production signing key (whose private half only CI holds) or a minisign
    // install on the test machine. Production callers always get the real check.
    let verifySignature: @Sendable (_ checksumsURL: URL, _ signatureURL: URL) throws -> Void

    /// Production initializer — uses URLSession.shared for all network calls
    /// and the real minisign verification for the release signature.
    public init(repo: String, currentVersion: String) {
        self.repo = repo
        self.currentVersion = currentVersion
        self.fetchData = { url in try await URLSession.shared.data(from: url) }
        self.verifySignature = Self.verifyMinisignSignature
    }

    /// Test initializer — accepts an injectable fetch function to stub network
    /// calls and (optionally) an injectable signature verifier to stub the
    /// minisign subprocess. Omitting `verifySignature` keeps the real check.
    init(
        repo: String,
        currentVersion: String,
        fetchData: @Sendable @escaping (URL) async throws -> (Data, URLResponse),
        verifySignature: @Sendable @escaping (_ checksumsURL: URL, _ signatureURL: URL) throws -> Void
            = ReleaseDownloader.verifyMinisignSignature
    ) {
        self.repo = repo
        self.currentVersion = currentVersion
        self.fetchData = fetchData
        self.verifySignature = verifySignature
    }
}
