// UpdateAdvisor+ReleaseTag.swift
//
// The release-tag grammar the advisory line will display. Overview: UpdateAdvisor.swift.

import Foundation

extension UpdateAdvisor {

    /// Accept only the project's published tag grammar:
    /// `vMAJOR.MINOR.PATCH` or `vMAJOR.MINOR.PATCH-beta-N`.
    nonisolated static func isDisplaySafeReleaseTag(_ tag: String) -> Bool {
        guard !tag.isEmpty,
              tag.utf8.count <= maximumReleaseTagLength,
              tag.first == "v"
        else { return false }

        let version = tag.dropFirst()
        let pieces = version.split(separator: "-", omittingEmptySubsequences: false)
        guard pieces.count == 1 || pieces.count == 3 else { return false }
        let core = pieces[0].split(separator: ".", omittingEmptySubsequences: false)
        guard core.count == 3,
              core.allSatisfy(Self.isASCIIDigits)
        else { return false }
        if pieces.count == 1 { return true }
        return pieces[1] == "beta"
            && Self.isASCIIDigits(pieces[2])
    }

    private nonisolated static func isASCIIDigits(_ value: Substring) -> Bool {
        !value.isEmpty && value.utf8.allSatisfy { (48...57).contains($0) }
    }
}
