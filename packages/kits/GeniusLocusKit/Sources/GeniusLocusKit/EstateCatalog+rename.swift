// EstateCatalog+rename.swift
//
// Renaming a registered estate.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    public mutating func rename(_ name: String, to newName: String) throws {
        try rename(name, to: newName, saving: { try $0.save() })
    }
}
