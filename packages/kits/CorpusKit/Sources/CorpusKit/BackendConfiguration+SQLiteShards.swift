// BackendConfiguration+SQLiteShards.swift
//
// `sqliteURLForShards`: the SQLite URL of a `.sqlite` `BackendConfiguration`.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

// MARK: - BackendConfiguration shard helper

extension BackendConfiguration {
    /// The SQLite URL of a `.sqlite` backend; nil for other backends.
    /// Used for import-shard placement (the shard files live beside the estate
    /// so the install-key discipline applies uniformly; a non-SQLite backend
    /// makes the import take the serial path) and for the ingest queue mount's
    /// estate directory (`mountIngestQueue`).
    var sqliteURLForShards: URL? {
        if case let .sqlite(url, _) = self { return url }
        return nil
    }
}
