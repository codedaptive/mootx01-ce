// NovelPoolSubmitter+PoolDirectory.swift
//
// Where the pool and the writable table live (NovelPoolSubmitter.swift).

import Foundation
import MootProductIdentity

extension NovelPoolSubmitter {

    // MARK: - Path resolution (public — consumed by the Autonomic Governor)

    /// Resolves the pool directory from environment or platform default.
    ///
    ///   1. `LATTICE_POOL_DIR` env var, if set and non-empty.
    ///   2. `Application Support/com.mootx01.lattice/pool/` (Apple platforms).
    ///   3. `XDG_DATA_HOME/mootx01/lattice/pool/` or
    ///      `~/.local/share/mootx01/lattice/pool/` (non-Apple).
    ///
    /// Public so the resident Autonomic Governor can resolve the same directory
    /// the submitter writes to when it drives `PoolReducer.reduce`. The
    /// submitter (write side) and the reducer trigger (read side) MUST agree on
    /// this path, so it lives here as the single source of truth.
    public static func poolDirectory() -> URL {
        resolvePoolDirectory()
    }

    /// Resolves the writable WordClassTable artifact the reducer merges into.
    ///
    /// This is the SIBLING of the pool directory — `WordClassTable.json` in the
    /// pool dir's parent (the `…/lattice/` root). It is the writable artifact
    /// `PoolReducer.reduce` updates in place; it is NOT the read-only bundled
    /// `Resources/WordClassTable.json` that `WordClassTable.loadBundled` reads.
    /// The reducer cannot write into the app bundle, so the merged artifact
    /// lands here for the next table load to consume (cookbook §1.3/§2.2: the
    /// table is a pinned snapshot; the reducer produces the next snapshot).
    ///
    /// Override the whole location with `LATTICE_POOL_DIR` (the artifact then
    /// sits beside that directory).
    public static func tableArtifactURL() -> URL {
        // The pool dir is `…/lattice/pool`; the artifact is `…/lattice/WordClassTable.json`.
        resolvePoolDirectory()
            .deletingLastPathComponent()
            .appendingPathComponent("WordClassTable.json", isDirectory: false)
    }

    /// The folder that holds the pool and the merged table inside an
    /// install's own base directory, on the platforms that resolve it that
    /// way. Distinct from `MootProductIdentity.Storage.latticeFolder`
    /// (`com.mootx01.lattice`): that one sits BESIDE the install's folder
    /// under Application Support, because on Apple the pool is machine-wide,
    /// shared across installs.
    static let configurationLatticeFolder = "lattice"

    /// The pool folder inside whichever lattice folder applies.
    static let poolFolder = "pool"

    /// The Apple rule: `<Application Support>/com.mootx01.lattice/pool`. Pure
    /// path arithmetic; touches nothing.
    static func applePoolDirectory(applicationSupport: URL) -> URL {
        applicationSupport
            .appendingPathComponent(MootProductIdentity.Storage.latticeFolder, isDirectory: true)
            .appendingPathComponent(poolFolder, isDirectory: true)
    }

    /// The rule for a platform that keeps the pool inside the install's own
    /// base directory: `<configuration>/lattice/pool`. Pure path arithmetic.
    static func configuredPoolDirectory(configurationDirectory: URL) -> URL {
        configurationDirectory
            .appendingPathComponent(configurationLatticeFolder, isDirectory: true)
            .appendingPathComponent(poolFolder, isDirectory: true)
    }

    /// The non-Apple base directory: `${XDG_DATA_HOME:-<home>/.local/share}/
    /// mootx01`. The folder name is the product identity's `unixDataFolder`.
    static func unixConfigurationDirectory(dataHome: URL) -> URL {
        dataHome.appendingPathComponent(
            MootProductIdentity.Storage.unixDataFolder, isDirectory: true)
    }

    /// Resolves the pool directory from environment or platform default.
    static func resolvePoolDirectory() -> URL {
        if let envDir = ProcessInfo.processInfo.environment["LATTICE_POOL_DIR"],
           !envDir.isEmpty {
            return URL(fileURLWithPath: envDir, isDirectory: true)
        }
        #if canImport(AppKit) || canImport(UIKit)
        // Apple platforms: Application Support container.
        let appSupport = FileManager.default.urls(
            for: .applicationSupportDirectory,
            in: .userDomainMask
        ).first ?? URL(fileURLWithPath: NSHomeDirectory())
            .appendingPathComponent("Library/Application Support")
        return applePoolDirectory(applicationSupport: appSupport)
        #else
        // Non-Apple: XDG_DATA_HOME or ~/.local/share
        let dataHome: String
        if let xdg = ProcessInfo.processInfo.environment["XDG_DATA_HOME"], !xdg.isEmpty {
            dataHome = xdg
        } else {
            dataHome = "\(NSHomeDirectory())/.local/share"
        }
        return configuredPoolDirectory(
            configurationDirectory: unixConfigurationDirectory(
                dataHome: URL(fileURLWithPath: dataHome, isDirectory: true)))
        #endif
    }
}
