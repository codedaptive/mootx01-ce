// RequiredModels+Parse.swift
//
// Parsing the required-model list and its path and digest checks.

import CryptoKit
import Foundation
import MootInstallerCore
import MootProductIdentity

extension RequiredModels {
    /// Parse the list's text: `#` lines and blank lines are skipped, every
    /// other line is six tab-separated columns (see the list's header).
    static func parse(_ text: String) throws -> [Package] {
        var packages: [Package] = []
        for (index, line) in text.split(separator: "\n", omittingEmptySubsequences: false).enumerated() {
            if line.trimmingCharacters(in: .whitespaces).isEmpty || line.hasPrefix("#") { continue }
            let number = index + 1
            let columns = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            guard columns.count == 6 else {
                throw ModelInstallError("required-model list line \(number): expected 6 tab-separated columns, found \(columns.count)")
            }
            guard ["apple", "linux"].contains(columns[1]) else {
                throw ModelInstallError("required-model list line \(number): platform \(columns[1]) is not apple or linux")
            }
            guard isHex64(columns[4]) else {
                throw ModelInstallError("required-model list line \(number): the asset sha256 is not 64 lowercase hex")
            }
            var pins: [Pin] = []
            for field in columns[5].split(separator: ",") {
                let parts = field.split(separator: "=", maxSplits: 1).map(String.init)
                guard parts.count == 2, isSafeRelativePath(parts[0]) else {
                    throw ModelInstallError("required-model list line \(number): pin \(field) is not path=sha256")
                }
                let isDirectory = parts[1].hasPrefix("dir:")
                let digest = isDirectory ? String(parts[1].dropFirst(4)) : parts[1]
                guard isHex64(digest) else {
                    throw ModelInstallError("required-model list line \(number): pin \(parts[0]) has no 64-hex digest")
                }
                pins.append(Pin(path: parts[0], sha256: digest, isDirectory: isDirectory))
            }
            guard !pins.isEmpty, isSafeRelativePath(columns[0]) else {
                throw ModelInstallError("required-model list line \(number): no pins, or an unsafe model id")
            }
            packages.append(Package(id: columns[0], platform: columns[1], releaseTag: columns[2],
                                    asset: columns[3], sha256: columns[4], pins: pins))
        }
        return packages
    }

    /// The required packages of `platform`, from the list shipped in this binary.
    static func packages(platform: String = thisPlatform) throws -> [Package] {
        try parse(RequiredModelsList.tsv).filter { $0.platform == platform }
    }

    private static func isHex64(_ text: String) -> Bool {
        text.utf8.count == 64 && text.utf8.allSatisfy { (48...57).contains($0) || (97...102).contains($0) }
    }

    /// A relative path with no empty, `.` or `..` component, no leading `/`,
    /// and no `\\` or `:` (a Windows separator or drive), on every platform.
    private static func isSafeRelativePath(_ text: String) -> Bool {
        !text.isEmpty && !text.hasPrefix("/") && !text.contains("\\") && !text.contains(":")
            && text.split(separator: "/", omittingEmptySubsequences: false).allSatisfy { !$0.isEmpty && $0 != "." && $0 != ".." }
    }
}
