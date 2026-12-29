// EstateRecordKind.swift
//
// Whether a record is stored in the catalog file or exists for one invocation.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

/// Whether a record is stored in `estatecatalog.json` or exists for one invocation.
public enum EstateRecordKind: String, Sendable, Codable, Equatable {
    case registered
    case transient
}
