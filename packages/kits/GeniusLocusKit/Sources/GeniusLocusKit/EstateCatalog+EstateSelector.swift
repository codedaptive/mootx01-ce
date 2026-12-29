// EstateCatalog+EstateSelector.swift
//
// The split of a `--db <value>` or `register <value>` argument.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// The split of a `--db <value>` or `register <value>` argument into the
    /// path before the last component and the name that is the last component.
    /// A bare `~` or a leading `~/` expands to the process home and nothing
    /// else does (`~user` stays literal); a relative pathname is relative to
    /// the working directory. A value with no separator has a nil path.
    public struct EstateSelector: Sendable, Equatable {
        public let name: String
        public let path: URL?

        public init(_ value: String) throws {
            let expanded = Self.expandingTilde(value)
            let trimmed = expanded.unicodeScalars.last == "/" && expanded.unicodeScalars.count > 1
                ? String(expanded.unicodeScalars.dropLast()) : expanded
            guard !trimmed.isEmpty else { throw EstateCatalogError.invalidName(value) }
            let scalars = trimmed.unicodeScalars
            if let slash = scalars.lastIndex(of: "/") {
                let name = String(scalars[scalars.index(after: slash)...])
                let dir = String(scalars[..<slash])
                guard EstateCatalog.isValidName(name) else { throw EstateCatalogError.invalidName(value) }
                let base = dir.isEmpty ? "/" : dir
                self.name = name
                self.path = URL(fileURLWithPath: base, isDirectory: true).standardizedFileURL
            } else {
                guard EstateCatalog.isValidName(trimmed) else { throw EstateCatalogError.invalidName(value) }
                self.name = trimmed
                self.path = nil
            }
        }

        /// `path/name/` when a path was given, nil otherwise.
        public var directory: URL? {
            path?.appendingPathComponent(name, isDirectory: true).standardizedFileURL
        }

        static func expandingTilde(_ value: String) -> String {
            let home = NSHomeDirectory()
            if value == "~" { return home }
            if MootProductIdentity.hasUnicodeScalarPrefix(value, "~/") { return home + String(value.unicodeScalars.dropFirst()) }
            return value
        }
    }
}
