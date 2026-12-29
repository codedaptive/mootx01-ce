// ParsedSemanticVersion.swift
//
// The SemVer value `ReleaseDownloader.isVersion(_:newerThan:)` compares,
// with pre-release precedence.

import Foundation

struct ParsedSemanticVersion: Comparable {
    private enum PrereleaseIdentifier: Equatable {
        case numeric(Int)
        case text(String)
    }

    private let core: [Int]
    private let prerelease: [PrereleaseIdentifier]?

    init?(_ source: String) {
        let trimmed = source.trimmingCharacters(in: .whitespacesAndNewlines)
        let raw = trimmed.hasPrefix("v") ? String(trimmed.dropFirst()) : trimmed
        let versionParts = raw.split(
            separator: "-",
            maxSplits: 1,
            omittingEmptySubsequences: false
        )
        guard let coreText = versionParts.first, !coreText.isEmpty else { return nil }
        let coreParts = coreText.split(separator: ".", omittingEmptySubsequences: false)
        guard !coreParts.isEmpty, coreParts.count <= 3 else { return nil }

        var parsedCore = [0, 0, 0]
        for (index, part) in coreParts.enumerated() {
            guard !part.isEmpty, part.allSatisfy(\.isNumber), let value = Int(part) else {
                return nil
            }
            parsedCore[index] = value
        }
        core = parsedCore

        if versionParts.count == 1 {
            prerelease = nil
            return
        }

        let identifiers = versionParts[1].split(
            separator: ".",
            omittingEmptySubsequences: false
        )
        guard !identifiers.isEmpty else { return nil }
        var parsedIdentifiers: [PrereleaseIdentifier] = []
        for identifier in identifiers {
            guard !identifier.isEmpty,
                  identifier.unicodeScalars.allSatisfy({
                      (48...57).contains($0.value)
                          || (65...90).contains($0.value)
                          || (97...122).contains($0.value)
                          || $0.value == 45
                  })
            else { return nil }
            if identifier.allSatisfy(\.isNumber), let value = Int(identifier) {
                parsedIdentifiers.append(.numeric(value))
            } else {
                parsedIdentifiers.append(.text(String(identifier)))
            }
        }
        prerelease = parsedIdentifiers
    }

    static func < (lhs: Self, rhs: Self) -> Bool {
        if lhs.core != rhs.core {
            return lhs.core.lexicographicallyPrecedes(rhs.core)
        }
        switch (lhs.prerelease, rhs.prerelease) {
        case (nil, nil):
            return false
        case (nil, .some(_)):
            return false
        case (.some(_), nil):
            return true
        case let (.some(lhsIDs), .some(rhsIDs)):
            for (lhsID, rhsID) in zip(lhsIDs, rhsIDs) {
                guard lhsID != rhsID else { continue }
                switch (lhsID, rhsID) {
                case let (.numeric(lhsValue), .numeric(rhsValue)):
                    return lhsValue < rhsValue
                case (.numeric, .text):
                    return true
                case (.text, .numeric):
                    return false
                case let (.text(lhsValue), .text(rhsValue)):
                    // SemVer splits prerelease identifiers on ".", not "-", so
                    // this project's "beta-NN" suffix arrives here as ONE text
                    // identifier rather than ("beta", NN). Plain string order
                    // then puts "beta-100" BEFORE "beta-99", and the candidate
                    // pipeline permits 3+ digit counters — so beta-100 would be
                    // judged older than beta-99 and never offered as an
                    // upgrade. Compare a trailing numeric run numerically when
                    // the non-numeric prefixes match; fall back to string order
                    // otherwise, which preserves plain SemVer behavior for
                    // every identifier that is not of this shape.
                    let lhsSplit = Self.splitTrailingNumber(lhsValue)
                    let rhsSplit = Self.splitTrailingNumber(rhsValue)
                    if let lhsNum = lhsSplit.number, let rhsNum = rhsSplit.number,
                       lhsSplit.prefix == rhsSplit.prefix {
                        return lhsNum < rhsNum
                    }
                    return lhsValue < rhsValue
                }
            }
            return lhsIDs.count < rhsIDs.count
        }
    }

    /// Split a trailing run of ASCII digits off an identifier:
    /// "beta-08" → ("beta-", 8); "beta" → ("beta", nil).
    /// Used so "beta-100" sorts after "beta-99" (see the .text case in `<`).
    static func splitTrailingNumber(_ value: String) -> (prefix: String, number: Int?) {
        let digits = value.reversed().prefix { $0.isASCII && $0.isNumber }
        guard !digits.isEmpty else { return (value, nil) }
        let suffix = String(digits.reversed())
        // Refuse absurd digit runs rather than overflow Int.
        guard suffix.count <= 18, let number = Int(suffix) else { return (value, nil) }
        return (String(value.dropLast(suffix.count)), number)
    }
}
