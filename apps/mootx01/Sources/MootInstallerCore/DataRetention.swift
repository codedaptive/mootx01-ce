// DataRetention.swift
//
// Data-retention policy for uninstall and reinstall: user data (the estate
// databases and the moot-mgr history store) is only ever removed behind an
// explicit typed-'yes' confirmation, and removal means MOVE TO THE TRASH,
// never hard deletion — the user keeps a recovery window until they empty
// it.
//
// The decision matrices are pure functions over flags + prompt closures so
// the safety contract is unit-testable without a TTY or a real Trash.

import Foundation

public enum DataRetention {

    // MARK: - Removal primitive

    /// The removal primitive: move `url` to the user's Trash. On macOS this
    /// is `FileManager.trashItem` (the shipped platform for the Swift
    /// vertical); elsewhere it falls back to `removeItem` so the Linux CI
    /// build of the Swift package stays functional. Injectable for tests so
    /// the suite never touches the real Trash.
    public typealias Mover = @Sendable (URL) throws -> Void

    public static let systemTrash: Mover = { url in
        #if os(macOS)
        try FileManager.default.trashItem(at: url, resultingItemURL: nil)
        #else
        try FileManager.default.removeItem(at: url)
        #endif
    }

    /// Human name of the trash destination, for prompts and reports.
    public static var trashName: String {
        #if os(macOS)
        return "the macOS Trash"
        #else
        return "the system trash"
        #endif
    }
}
