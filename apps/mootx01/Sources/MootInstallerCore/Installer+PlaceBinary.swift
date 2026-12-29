// Installer+PlaceBinary.swift
//
// Places the running `mootx01` binary in the install directory and on PATH.

import Foundation

extension Installer {
    /// Copy the running `mootx01` binary into the standard install
    /// directory and put a wrapper for it onto PATH. Mirrors codegraph's
    /// install layout: a self-contained executable lands at
    /// `<home>/.mootx01/bin/mootx01`, and `<home>/.local/bin/mootx01`
    /// exec-wrappers to it so the command resolves from any shell.
    ///
    /// Client configs get the placed binary's absolute path, never the path the
    /// command was run from. Copying to a stable location first means the wiring
    /// survives moving or deleting the source binary; a CWD or dev-tree path would not.
    ///
    /// Re-install is overwrite-safe: an existing placed binary is
    /// replaced and an existing PATH entry is rewritten.
    ///
    /// - Parameters:
    ///   - sourcePath: absolute path of the binary to copy (the running
    ///     executable, i.e. `Bundle.main.executablePath`).
    ///   - homeDirectory: user's home directory. Inject in tests.
    ///   - force: when `true`, the copy proceeds even when `sourcePath`
    ///     resolves to the same file as the install destination. The
    ///     default `false` preserves the install-from-placed-binary
    ///     guard (skipping the copy prevents a self-destructive
    ///     remove-then-copy cycle). Pass `true` from `mootx01 upgrade`
    ///     where the source is always a freshly built binary at a
    ///     different path. Do NOT pass `true` when `sourcePath` already
    ///     resolves to the install destination — the code removes dest
    ///     before copying, so source-equals-dest with force:true will
    ///     throw a file-not-found error.
    /// - Returns: the absolute path of the placed binary
    ///   (`installedBinaryURL`) — feed this into `install(...)` as the
    ///   client config `command`.
    /// - Throws: filesystem errors (copy, chmod, or PATH-wrapper write failure).
    @discardableResult
    public static func placeBinary(
        sourcePath: String,
        homeDirectory: URL,
        force: Bool = false
    ) throws -> String {
        let fm = FileManager.default
        let destURL = MootPaths.installedBinaryURL(homeDirectory: homeDirectory)
        let binDir = MootPaths.installedBinaryDirURL(homeDirectory: homeDirectory)
        let symlinkURL = MootPaths.binarySymlinkURL(homeDirectory: homeDirectory)
        let localBinDir = MootPaths.localBinDirURL(homeDirectory: homeDirectory)

        // 1. Resolve the source to its REAL path first. When `mootx01 install`
        //    is run from the already-installed binary, it was launched via the
        //    ~/.local/bin/mootx01 PATH entry, and copying that entry verbatim
        //    would land the PATH shim (a wrapper script, or a self-referential
        //    symlink that fails with ELOOP) at dest, breaking every
        //    subsequent install. Resolve symlinks AND the wrapper script so we
        //    always copy the real Mach-O binary.
        let realSource = resolvePathWrapper(
            URL(fileURLWithPath: sourcePath).resolvingSymlinksInPath())
        try fm.createDirectory(at: binDir, withIntermediateDirectories: true)

        // When force is false (default install path), skip the copy if the source
        // already IS the installed binary — removing dest would delete the source
        // itself. When force is true (upgrade path), always copy regardless of
        // path equality so a newly built binary replaces the installed one.
        // Skip straight to (re)perms + PATH wrapper when the copy is skipped.
        if force || realSource.standardizedFileURL.path != destURL.standardizedFileURL.path {
            // Remove any prior placed binary OR stale/looped symlink at dest so
            // the fresh copy lands cleanly (removeItem on a symlink unlinks it,
            // even a self-referential one).
            if fm.fileExists(atPath: destURL.path)
                || (try? fm.destinationOfSymbolicLink(atPath: destURL.path)) != nil {
                try fm.removeItem(at: destURL)
            }
            try fm.copyItem(at: realSource, to: destURL)

            // 4. Copy every SPM resource bundle sitting beside the source binary
            //    into the install dir. A Swift executable that links a target using
            //    `Bundle.module` fatalErrors at the static-init that first touches
            //    the bundle if the `<Target>_<Target>.bundle` is not co-located with
            //    the executable. The release build emits these next to the binary;
            //    placement must carry them or the placed binary crashes on first use
            //    of any resource (e.g. moot-mgr's LatticeLib FDC data on /api/graph).
            //
            //    This is intentionally inside the copy guard: when the source resolves
            //    to the same path as the install destination (reinstall-from-placed-
            //    binary path), the bundles are already present in binDir and there is
            //    nothing to copy. Running copyResourceBundles in that case would scan
            //    binDir for *.bundle siblings, then try to copy each into binDir itself
            //    — which first removes the bundle (step 1 of the copy helper) and then
            //    fails to copy the now-deleted source, leaving the install broken.
            try copyResourceBundles(besideSource: realSource, toDir: binDir)
        }

        // 2. Mark the placed binary executable (0755). copyItem preserves
        //    the source mode, but a build product copied from a sandbox or
        //    archive may lose the bit — set it explicitly to be safe.
        try fm.setAttributes(
            [.posixPermissions: 0o755],
            ofItemAtPath: destURL.path
        )

        // 3. (Re)write the PATH wrapper. Remove any existing entry first
        //    (regular file, prior wrapper, OR dangling legacy symlink).
        try fm.createDirectory(at: localBinDir, withIntermediateDirectories: true)
        try writePathWrapper(at: symlinkURL, execTarget: destURL)

        // 4. Create the same-directory proxy symlink `mootx01-proxy → mootx01`.
        //    This is a RELATIVE symlink (target is just "mootx01", not an absolute
        //    path) so the link survives home-directory moves or username changes.
        //    Placement: same directory as the binary (binDir) — load-bearing for
        //    Bundle.main resource resolution (both `mootx01` and `mootx01-proxy`
        //    must resolve to the same directory so SPM bundles are found).
        //    Clients whose MCP config schema supports only a bare command string
        //    (no separate args array) use `mootx01-proxy` as their command;
        //    ArgvDispatch then invokes the `proxy` subcommand automatically.
        let proxySymlinkURL = MootPaths.proxySymlinkURL(homeDirectory: homeDirectory)
        if fm.fileExists(atPath: proxySymlinkURL.path)
            || (try? fm.destinationOfSymbolicLink(atPath: proxySymlinkURL.path)) != nil {
            try fm.removeItem(at: proxySymlinkURL)
        }
        try fm.createSymbolicLink(atPath: proxySymlinkURL.path, withDestinationPath: "mootx01")

        // 5. Create the sibling botLink symlink `mootx01-botLink → mootx01`
        //    Same relative-symlink and same-directory rationale as
        //    the proxy symlink above. Cloud agents exec `mootx01-botLink
        //    <subcommand>` over a permissioned one-shot shell; ArgvDispatch
        //    prepends the `botlink` subcommand automatically. Uninstall
        //    symmetry matches the proxy sibling: both live inside the
        //    install root that `removePlacedBinary` removes wholesale, so
        //    neither needs an individual unlink there.
        let botLinkSymlinkURL = MootPaths.botLinkSymlinkURL(homeDirectory: homeDirectory)
        if fm.fileExists(atPath: botLinkSymlinkURL.path)
            || (try? fm.destinationOfSymbolicLink(atPath: botLinkSymlinkURL.path)) != nil {
            try fm.removeItem(at: botLinkSymlinkURL)
        }
        try fm.createSymbolicLink(atPath: botLinkSymlinkURL.path, withDestinationPath: "mootx01")

        return destURL.path
    }
}
