// EstateCatalog+isValidName.swift
//
// The estate-name rule.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    public static func isValidName(_ name: String) -> Bool {
        !name.isEmpty && name != "." && name != ".."
            && !name.unicodeScalars.contains("/") && !name.unicodeScalars.contains("\\")
    }
}
