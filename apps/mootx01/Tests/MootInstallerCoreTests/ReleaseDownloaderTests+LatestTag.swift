// ReleaseDownloaderTests+LatestTag.swift
//
// ReleaseDownloader.latestTag: release ordering against the current version.
// All network calls are stubbed via mockFetch.

import Foundation
import Testing
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif
@testable import MootInstallerCore

extension ReleaseDownloaderTests {
    // MARK: latestTag

    @Test func latestTagWithoutTagNameThrowsInvalidAPIResponse() async throws {
        let downloader = ReleaseDownloader(
            repo: testRepo, currentVersion: "1.0.0",
            fetchData: mockFetch([ok(apiURL, #"{"name":"release without a tag"}"#)]))
        for ignoringOrder in [false, true] {
            do {
                if ignoringOrder {
                    _ = try await downloader.latestTagIgnoringOrder()
                } else {
                    _ = try await downloader.latestTag()
                }
                Issue.record("missing tag_name must be refused; ignoringOrder=\(ignoringOrder)")
            } catch UpgradeError.invalidAPIResponse(let detail) {
                #expect(detail == "missing tag_name in GitHub releases/latest response")
            }
        }
    }

    /// When the GitHub API returns the same version that is installed, latestTag()
    /// must return nil to signal that no upgrade is needed.
    @Test func latestTagReturnsNilWhenAlreadyCurrent() async throws {
        let json = #"{"tag_name":"v1.0.0","name":"Release v1.0.0"}"#
        let downloader = ReleaseDownloader(
            repo: testRepo,
            currentVersion: "1.0.0",
            fetchData: mockFetch([ok(apiURL, json)]))

        let tag = try await downloader.latestTag()
        #expect(tag == nil, "Should return nil when the remote tag matches currentVersion")
    }

    /// When the GitHub API returns a higher version, latestTag() must return the
    /// raw tag string (including the leading v) so the caller can build the asset URL.
    @Test func latestTagReturnsTagWhenNewerAvailable() async throws {
        let json = #"{"tag_name":"v1.1.0","name":"Release v1.1.0"}"#
        let downloader = ReleaseDownloader(
            repo: testRepo,
            currentVersion: "1.0.0",
            fetchData: mockFetch([ok(apiURL, json)]))

        let tag = try await downloader.latestTag()
        #expect(tag == "v1.1.0", "Should return the raw tag when a newer version exists")
    }

    /// A stable release outranks a beta with the same numeric core.
    @Test func latestStableTagOutranksCurrentBeta() async throws {
        let json = #"{"tag_name":"v1.1.0","name":"Release v1.1.0"}"#
        let downloader = ReleaseDownloader(
            repo: testRepo,
            currentVersion: "1.1.0-beta-03",
            fetchData: mockFetch([ok(apiURL, json)]))

        let tag = try await downloader.latestTag()
        #expect(tag == "v1.1.0")
    }

    /// The zero-padded beta sequence remains ordered before the stable release.
    @Test func laterBetaSequenceOutranksEarlierBeta() async throws {
        let json = #"{"tag_name":"1.1.0-beta-04","name":"Beta 04"}"#
        let downloader = ReleaseDownloader(
            repo: testRepo,
            currentVersion: "1.1.0-beta-03",
            fetchData: mockFetch([ok(apiURL, json)]))

        let tag = try await downloader.latestTag()
        #expect(tag == "1.1.0-beta-04")
    }

    /// A three-digit beta counter must sort AFTER a two-digit one.
    ///
    /// SemVer splits prerelease identifiers on "." and not "-", so this
    /// project's `beta-NN` suffix is a single TEXT identifier. Plain string
    /// order puts "beta-100" before "beta-99", which would silently stop
    /// offering upgrades once the candidate counter reached three digits — and
    /// the candidate pipeline explicitly permits `[0-9]{2,}`.
    @Test func threeDigitBetaCounterOutranksTwoDigit() async throws {
        #expect(
            ReleaseDownloader.isVersion("1.1.0-beta-100", newerThan: "1.1.0-beta-99"),
            "beta-100 must be newer than beta-99; plain string order gets this backwards")
        #expect(
            !ReleaseDownloader.isVersion("1.1.0-beta-99", newerThan: "1.1.0-beta-100"),
            "the comparison must be antisymmetric across the digit-count boundary")
        // Ordinary same-width ordering is unaffected.
        #expect(ReleaseDownloader.isVersion("1.1.0-beta-09", newerThan: "1.1.0-beta-08"))
        // A stable release still outranks any beta with the same core.
        #expect(ReleaseDownloader.isVersion("1.1.0", newerThan: "1.1.0-beta-100"))
    }

    /// `latestTagIgnoringOrder` reports what is published without judging
    /// whether it is newer, so the CLI can distinguish "you are current" from
    /// "you are AHEAD of the feed" — the case where a beta tester is told
    /// "Already up to date" while the feed sits at an older stable release.
    @Test func latestTagIgnoringOrderReportsOlderRemote() async throws {
        let json = #"{"tag_name":"v1.0.38","name":"Release v1.0.38"}"#
        let downloader = ReleaseDownloader(
            repo: testRepo,
            currentVersion: "1.1.0-beta-08",
            fetchData: mockFetch([ok(apiURL, json)]))

        // The ordering-aware call says "nothing to offer"...
        #expect(try await downloader.latestTag() == nil)
        // ...while the plain read still reports what is actually published.
        #expect(try await downloader.latestTagIgnoringOrder() == "v1.0.38")
    }
}
