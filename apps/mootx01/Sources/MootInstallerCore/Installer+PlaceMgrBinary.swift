// Installer+PlaceMgrBinary.swift
//
// Places the `moot-mgr` console binary beside `mootx01` and on PATH.

import Foundation

extension Installer {
    /// Copy the `moot-mgr` console binary into the install directory beside
    /// `mootx01` and put a wrapper for it onto PATH. Same overwrite-safe contract as
    /// `placeBinary`. moot-mgr ships next to mootx01 in the macOS release
    /// archive, so its source is the sibling of the running executable.
    ///
    /// Returns `nil` (rather than throwing) when there is no moot-mgr to
    /// install — `sourceMgrPath` is absent/missing AND nothing is already
    /// placed. That happens for a dev build of `mootx01` alone, or a Linux
    /// install; the caller skips the LaunchAgent in that case.
    ///
    /// - Parameters:
    ///   - sourceMgrPath: absolute path of the moot-mgr binary to copy
    ///     (the sibling of the running `mootx01`), or `nil` if unknown.
    ///   - homeDirectory: user's home directory. Inject in tests.
    /// - Returns: the placed binary path, or `nil` when nothing was installed.
    /// - Throws: filesystem errors (copy, chmod, or PATH-wrapper write failure).
    @discardableResult
    public static func placeMgrBinary(
        sourceMgrPath: String?,
        homeDirectory: URL
    ) throws -> String? {
        let fm = FileManager.default
        let destURL = MootPaths.installedMgrBinaryURL(homeDirectory: homeDirectory)
        let binDir = MootPaths.installedBinaryDirURL(homeDirectory: homeDirectory)
        let symlinkURL = MootPaths.mgrSymlinkURL(homeDirectory: homeDirectory)
        let localBinDir = MootPaths.localBinDirURL(homeDirectory: homeDirectory)

        // Resolve the source only if one was supplied and actually exists.
        var realSource: URL?
        if let sourceMgrPath, fm.fileExists(atPath: sourceMgrPath) {
            realSource = URL(fileURLWithPath: sourceMgrPath).resolvingSymlinksInPath()
        }
        // Nothing to copy and nothing already placed → no console to install.
        if realSource == nil && !fm.fileExists(atPath: destURL.path) {
            return nil
        }

        try fm.createDirectory(at: binDir, withIntermediateDirectories: true)

        // Copy only when the source differs from the destination (a re-install
        // run against the already-placed copy has nothing to do).
        if let realSource,
           realSource.standardizedFileURL.path != destURL.standardizedFileURL.path {
            if fm.fileExists(atPath: destURL.path)
                || (try? fm.destinationOfSymbolicLink(atPath: destURL.path)) != nil {
                try fm.removeItem(at: destURL)
            }
            try fm.copyItem(at: realSource, to: destURL)
        }

        try fm.setAttributes([.posixPermissions: 0o755], ofItemAtPath: destURL.path)

        try fm.createDirectory(at: localBinDir, withIntermediateDirectories: true)
        try writePathWrapper(at: symlinkURL, execTarget: destURL)

        // Carry moot-mgr's SPM resource bundles into the install dir alongside
        // the binary. moot-mgr links LatticeLib/EideticLib (and swift-crypto),
        // each of which ships a `<Target>_<Target>.bundle` that `Bundle.module`
        // resolves relative to the executable; without them the placed console
        // hard-crashes the first time it touches a bundled resource. realSource
        // is non-nil here whenever a fresh moot-mgr was actually copied; on a
        // copy-skipped re-install there is nothing new to carry.
        if let realSource {
            try copyResourceBundles(besideSource: realSource, toDir: binDir)
        }

        return destURL.path
    }
}
