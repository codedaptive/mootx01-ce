// ResidentHost+Accessors.swift
//
// The port file location, the bound HTTP port and the owned handles.

import Foundation
import MootProductIdentity
import GeniusLocusKit
import OSLog

extension ResidentHost {
    /// §12 `mgr.port` location for the production host: the mootx01
    /// configuration directory (`EstateCatalog.configurationDirectory`, the
    /// same folder the daemon's port file and the estate catalog live in), so
    /// `mootx01 status` and the dashboard find it beside the daemon's.
    public static var defaultPortFileURL: URL {
        EstateCatalog.configurationDirectory.appendingPathComponent("mgr.port", isDirectory: false)
    }

    /// The HTTP port actually bound (resolves an OS-assigned port when 0 was given).
    public func boundHTTPPort() async -> UInt16 {
        await httpAPI?.boundPort() ?? config.httpPort
    }

    /// The owned manager, for in-process consumers/tests. `nonisolated` because
    /// `manager` is an immutable `let` (an actor reference is `Sendable`).
    public nonisolated func managerHandle() -> MootManager { manager }

    /// The owned admin engine, returned as a handle. Only tests call this accessor
    /// (AdminPlaneGatedTests); no production code does. It is the Swift counterpart
    /// of the Rust port's `admin_handle` (docs/reference/MOOT_MGR_INTERFACE.md).
    /// `nonisolated` because `admin` is an immutable `let`
    /// and `EstateAdmin` is an actor, which is `Sendable`.
    public nonisolated func adminHandle() -> EstateAdmin { admin }
}
