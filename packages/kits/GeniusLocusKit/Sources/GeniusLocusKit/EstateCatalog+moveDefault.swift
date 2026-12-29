// EstateCatalog+moveDefault.swift
//
// Changing the default database location.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    /// Change the default database location. When implemented it moves each
    /// `<estatename>/[estate files]` under the old location to
    /// `<newLocation>/<estatename>/`, rewrites the affected records and the
    /// recorded default location, and removes the old `databases` directory,
    /// leaving the configuration directory holding only configuration files.
    ///
    /// Not available in this version: refuses without touching anything. The
    /// command that exposes it must run over stdio only and must refuse when
    /// any mootx01 server is running (system not idle); those gates are the
    /// command's, this is the storage operation behind them.
    public mutating func moveDefault(to newLocation: URL) throws {
        _ = newLocation
        throw EstateCatalogError.notAvailableInThisVersion(operation: "moveDefault")
    }
}
