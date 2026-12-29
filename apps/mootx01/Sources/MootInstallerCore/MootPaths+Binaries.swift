// MootPaths+Binaries.swift
//
// Install-side path constants: the installed binaries and their symlinks. Overview: MootPaths.swift.

import Foundation

extension MootPaths {

    /// Directory under the user's home where the `mootx01` binary is
    /// placed on `mootx01 install`. Mirrors codegraph's `~/.codegraph`
    /// versioned install root; for mootx01 the binary lives directly at
    /// `<home>/.mootx01/bin/mootx01` (single self-contained executable —
    /// no vendored runtime to version, so the simpler flat layout is used
    /// instead of codegraph's `versions/<tag>` + `current` symlink).
    ///
    /// - Parameter homeDirectory: the user's home directory. Inject in
    ///   tests; pass `FileManager.default.homeDirectoryForCurrentUser`.
    /// - Returns: `<home>/.mootx01/bin`. Does not touch the filesystem.
    public static func installedBinaryDirURL(homeDirectory: URL) -> URL {
        homeDirectory
            .appendingPathComponent(".mootx01", isDirectory: true)
            .appendingPathComponent("bin", isDirectory: true)
    }

    /// Absolute path of the placed `mootx01` binary inside the install
    /// directory. This is the path the installer writes into every MCP
    /// client's `mcpServers.<name>.command` so the entry never points at
    /// a CWD or dev-tree location.
    ///
    /// - Parameter homeDirectory: the user's home directory. Inject in
    ///   tests; pass `FileManager.default.homeDirectoryForCurrentUser`.
    /// - Returns: `<home>/.mootx01/bin/mootx01`. Does not touch the filesystem.
    public static func installedBinaryURL(homeDirectory: URL) -> URL {
        installedBinaryDirURL(homeDirectory: homeDirectory)
            .appendingPathComponent("mootx01", isDirectory: false)
    }

    /// Directory where the PATH launcher symlink is created. Mirrors
    /// codegraph's `~/.local/bin` default — the XDG-conventional location
    /// for user-installed executables.
    ///
    /// - Parameter homeDirectory: the user's home directory. Inject in
    ///   tests; pass `FileManager.default.homeDirectoryForCurrentUser`.
    /// - Returns: `<home>/.local/bin`. Does not touch the filesystem.
    public static func localBinDirURL(homeDirectory: URL) -> URL {
        homeDirectory
            .appendingPathComponent(".local", isDirectory: true)
            .appendingPathComponent("bin", isDirectory: true)
    }

    /// Absolute path of the PATH launcher symlink. Points at
    /// `installedBinaryURL`. Putting this on `$PATH` makes `mootx01`
    /// resolvable from any shell.
    ///
    /// - Parameter homeDirectory: the user's home directory. Inject in
    ///   tests; pass `FileManager.default.homeDirectoryForCurrentUser`.
    /// - Returns: `<home>/.local/bin/mootx01`. Does not touch the filesystem.
    public static func binarySymlinkURL(homeDirectory: URL) -> URL {
        localBinDirURL(homeDirectory: homeDirectory)
            .appendingPathComponent("mootx01", isDirectory: false)
    }

    /// Absolute path of the same-directory proxy symlink. The symlink sits
    /// beside the placed binary in `~/.mootx01/bin/` so that `Bundle.main`
    /// resource resolution works identically whether the process was launched
    /// as `mootx01` or `mootx01-proxy` (both resolve to the same install
    /// directory). Clients whose config schema cannot express a bare
    /// `command` + separate `args` array use this entry as the bare command
    /// — the argv0 name `mootx01-proxy` triggers `ArgvDispatch` to invoke
    /// the `proxy` subcommand automatically.
    ///
    /// Same-directory placement is load-bearing: `Bundle.main.bundleURL`
    /// resolves relative to the executable path, so the symlink MUST live
    /// next to the binary (not in `~/.local/bin/`).
    ///
    /// - Parameter homeDirectory: the user's home directory. Inject in
    ///   tests; pass `FileManager.default.homeDirectoryForCurrentUser`.
    /// - Returns: `<home>/.mootx01/bin/mootx01-proxy`. Does not touch
    ///   the filesystem.
    public static func proxySymlinkURL(homeDirectory: URL) -> URL {
        installedBinaryDirURL(homeDirectory: homeDirectory)
            .appendingPathComponent("mootx01-proxy", isDirectory: false)
    }

    /// Absolute path of the same-directory botLink symlink. Sits
    /// beside the placed binary in `~/.mootx01/bin/` for the same
    /// `Bundle.main` reasons as the proxy symlink above. Cloud agents exec
    /// `mootx01-botLink <subcommand>` by this name; the argv0 name triggers
    /// `ArgvDispatch` to prepend the `botlink` subcommand automatically.
    ///
    /// - Parameter homeDirectory: the user's home directory. Inject in
    ///   tests; pass `FileManager.default.homeDirectoryForCurrentUser`.
    /// - Returns: `<home>/.mootx01/bin/mootx01-botLink` (capital L — must
    ///   match `ArgvDispatch.botLinkInvocationName`). Does not touch the
    ///   filesystem.
    public static func botLinkSymlinkURL(homeDirectory: URL) -> URL {
        installedBinaryDirURL(homeDirectory: homeDirectory)
            .appendingPathComponent("mootx01-botLink", isDirectory: false)
    }
}
