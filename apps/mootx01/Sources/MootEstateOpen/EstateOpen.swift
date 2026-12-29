// EstateOpen.swift
//
// The one place every command opens the estate catalog. It runs these two
// steps in order:
//
//   (a) Windows base-directory adoption: the adoption capsule moves the
//       legacy %LOCALAPPDATA%\MOOTx01 base to the catalog's base,
//       %LOCALAPPDATA%\com.mootx01.ce, before the catalog opens. On Apple the
//       base directory never moves, so the step is a no-op. It stays in the
//       funnel so the step list is the same on every platform.
//
//   (b) EstateCatalog.open or EstateCatalog.open(selecting:) when a name
//       or path is given.
//
// Routing every command through this funnel guarantees the adoption always
// precedes the open, regardless of which command the operator invokes first
// after an upgrade on Windows. The parity test (EstateOpenTests.swift)
// checks the step names here against the shared fixture
// apps/mootx01/Tests/Fixtures/estate_open_steps.json.

import GeniusLocusKit

public enum EstateOpen {

    /// The ordered step names that `catalog(selecting:)` executes.
    ///
    /// `EstateOpenTests` checks this list against `estate_open_steps.json`.
    public static let steps: [String] = [
        "windows_base_adoption",
        "catalog_open",
    ]

    /// Open the estate catalog, running the pre-open adoption step first.
    ///
    /// - Parameter selecting: a registered estate name or `<dir>/<name>`
    ///   path for a transient estate. `nil` opens the active estate.
    /// - Throws: whatever `EstateCatalog.open` or `EstateCatalog.open(selecting:)`
    ///   throws on a catalog I/O error or a missing estate.
    public static func catalog(selecting db: String?) throws -> EstateCatalog {
        // step (a) makes no call here: the Apple base directory never moves,
        // and Swift has no Windows target.

        if let name = db {
            return try EstateCatalog.open(selecting: name)
        }
        return try EstateCatalog.open()
    }
}
