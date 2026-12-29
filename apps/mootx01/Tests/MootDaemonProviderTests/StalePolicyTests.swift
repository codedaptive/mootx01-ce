import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib
import SubstrateKernel

// Estate convergence adversarial matrix: production stale policy and denial classifier.
//
// Every clock and byte of randomness is injected. No test touches
// any real estate, provider directory, or Keychain: filesystem work happens
// in per-test scratch directories, Keychain work in recording fakes.
// Shared fixtures: EstateConvergenceSupport.swift.

// MARK: - 5. Production stale policy and denial classifier

@Suite("Stale-resolution policy and denial classification")
struct StalePolicyTests {

    private func censusMain(for url: URL) throws -> CensusCandidateRecord.Main {
        var status = stat()
        #expect(lstat(url.path, &status) == 0)
        let digest = SHA256.hash([UInt8](try Data(contentsOf: url)))
            .map { String(format: "%02x", $0) }.joined()
        return .present(
            bytes: UInt64(status.st_size), device: UInt64(status.st_dev),
            inode: UInt64(status.st_ino), linkCount: UInt64(status.st_nlink),
            digestSHA256Hex: digest
        )
    }

    @Test("a fresh resolution matching the census-derived candidate passes")
    func freshMatchPasses() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let file = scratch.url.appendingPathComponent("mootx01.sqlite")
        try Data("estate-bytes".utf8).write(to: file)
        let verdict = GrantResolutionPolicy.verify(
            resolvedURL: file, providerDerivedCandidateURL: file,
            censusMain: try censusMain(for: file), bookmarkWasStale: false
        )
        #expect(verdict == .accepted(staleAccepted: false))
    }

    @Test("a STALE resolution is accepted only when URL, fd identity, and digest all match census")
    func staleAcceptedOnlyOnFullMatch() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let file = scratch.url.appendingPathComponent("mootx01.sqlite")
        try Data("estate-bytes".utf8).write(to: file)
        let verdict = GrantResolutionPolicy.verify(
            resolvedURL: file, providerDerivedCandidateURL: file,
            censusMain: try censusMain(for: file), bookmarkWasStale: true
        )
        #expect(verdict == .accepted(staleAccepted: true))
    }

    @Test("a stale resolution to a different path than the provider derived refuses (path-only denial)")
    func staleWrongPathRefuses() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let file = scratch.url.appendingPathComponent("mootx01.sqlite")
        let other = scratch.url.appendingPathComponent("other.sqlite")
        try Data("estate-bytes".utf8).write(to: file)
        try Data("estate-bytes".utf8).write(to: other)
        let verdict = GrantResolutionPolicy.verify(
            resolvedURL: other, providerDerivedCandidateURL: file,
            censusMain: try censusMain(for: file), bookmarkWasStale: true
        )
        #expect(verdict == .refused(.pathMismatch))
    }

    @Test("content drift between census and resolution refuses")
    func contentDriftRefuses() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let file = scratch.url.appendingPathComponent("mootx01.sqlite")
        try Data("estate-bytes".utf8).write(to: file)
        let census = try censusMain(for: file)
        try Data("mutated-since-census".utf8).write(to: file)
        let verdict = GrantResolutionPolicy.verify(
            resolvedURL: file, providerDerivedCandidateURL: file,
            censusMain: census, bookmarkWasStale: false
        )
        #expect(verdict == .refused(.identityMismatch))
    }

    @Test("a symlink at the resolved location classifies as symlink denial (F4)")
    func symlinkDenial() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let real = scratch.url.appendingPathComponent("real.sqlite")
        try Data("estate-bytes".utf8).write(to: real)
        let link = scratch.url.appendingPathComponent("mootx01.sqlite")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: real)
        let verdict = GrantResolutionPolicy.verify(
            resolvedURL: link, providerDerivedCandidateURL: link,
            censusMain: try censusMain(for: real), bookmarkWasStale: false
        )
        #expect(verdict == .refused(.symlink))
    }

    @Test("a vacated path classifies as vacated (F4: ENOENT is the one absence answer)")
    func vacatedDenial() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let gone = scratch.url.appendingPathComponent("mootx01.sqlite")
        let census = CensusCandidateRecord.Main.present(
            bytes: 12, device: 1, inode: 2, linkCount: 1, digestSHA256Hex: "aa"
        )
        let verdict = GrantResolutionPolicy.verify(
            resolvedURL: gone, providerDerivedCandidateURL: gone,
            censusMain: census, bookmarkWasStale: false
        )
        #expect(verdict == .refused(.vacated))
    }
}
