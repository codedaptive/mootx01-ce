// ReleaseDownloader+LatestTag.swift
//
// Reads the newest published release tag and compares versions.

import Foundation

extension ReleaseDownloader {
    /// Fetches the latest GitHub release tag and compares it to the current version.
    ///
    /// Hits `https://api.github.com/repos/{repo}/releases/latest`, decodes
    /// `tag_name`, strips the leading `v` for semver comparison, and returns
    /// the raw tag string (e.g. "v1.1.0") if a newer version exists, or `nil`
    /// if the installed version is already current.
    ///
    /// - Returns: raw GitHub tag string if an upgrade is available, nil if current.
    /// - Throws: `UpgradeError.invalidAPIResponse` on JSON decode failure; network
    ///   errors from URLSession propagate as-is.
    public func latestTag() async throws -> String? {
        let apiURL = URL(string: "https://api.github.com/repos/\(repo)/releases/latest")!
        let (data, _) = try await fetchData(apiURL)

        // Decode tag_name from GitHub's releases/latest JSON response.
        guard
            let json = try JSONSerialization.jsonObject(with: data) as? [String: Any],
            let tagName = json["tag_name"] as? String
        else {
            throw UpgradeError.invalidAPIResponse("missing tag_name in GitHub releases/latest response")
        }

        // Strip leading 'v' for numeric semver comparison (e.g. "v1.1.0" → "1.1.0").
        let remoteVersion = tagName.hasPrefix("v") ? String(tagName.dropFirst()) : tagName

        guard isVersion(remoteVersion, newerThan: currentVersion) else {
            return nil  // already current
        }
        return tagName
    }

    /// The newest published tag, WITHOUT the "is it newer than us" filter.
    ///
    /// `latestTag()` returns nil for two different situations: "you are
    /// current" and "the published release is older than what you run".
    /// A caller that reads both as "up to date" misleads a prerelease tester,
    /// because `/releases/latest` never lists prereleases and the feed can sit
    /// several versions behind them. This lets the caller tell the two apart.
    ///
    /// Same endpoint and decode as `latestTag()`; no ordering judgment.
    public func latestTagIgnoringOrder() async throws -> String? {
        let apiURL = URL(string: "https://api.github.com/repos/\(repo)/releases/latest")!
        let (data, _) = try await fetchData(apiURL)
        guard
            let json = try JSONSerialization.jsonObject(with: data) as? [String: Any],
            let tagName = json["tag_name"] as? String
        else {
            throw UpgradeError.invalidAPIResponse("missing tag_name in GitHub releases/latest response")
        }
        return tagName
    }

    /// Semver precedence check, exposed so the CLI can warn before a pinned
    /// `--version` tag downgrades the installed binary.
    public static func isVersion(_ a: String, newerThan b: String) -> Bool {
        guard let parsedA = ParsedSemanticVersion(a), let parsedB = ParsedSemanticVersion(b)
        else { return false }
        return parsedB < parsedA
    }

    /// Compare two SemVer strings, including pre-release precedence.
    /// A stable version sorts after a beta with the same numeric core.
    /// Instance shim over the static implementation so both callers share
    /// exactly one comparison rule.
    private func isVersion(_ a: String, newerThan b: String) -> Bool {
        Self.isVersion(a, newerThan: b)
    }
}
