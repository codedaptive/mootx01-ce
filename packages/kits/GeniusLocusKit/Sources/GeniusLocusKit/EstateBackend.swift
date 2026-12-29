// EstateBackend.swift
//
// Which persistence backend holds an estate's database.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

/// Which persistence backend holds the estate's database.
public enum EstateBackend: Sendable, Equatable {
    /// `estate.sqlite` and its sidecars inside the record's directory. The
    /// default; a catalog entry without a `backend` field means this.
    case sqlite
    case postgresql(connectionString: String)

    /// The word `estatecatalog.json` records for each case.
    public var kindName: String {
        switch self {
        case .sqlite: return "sqlite"
        case .postgresql: return "postgresql"
        }
    }
}
