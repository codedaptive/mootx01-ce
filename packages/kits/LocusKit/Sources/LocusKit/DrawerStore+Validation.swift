// DrawerStore+Validation.swift
//
// Argument validation shared by the write paths.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Parse a row id string to a UUID for the audit event, or throw.
    /// The audit event's rowId is a real UUID and is sealed into the
    /// content-id; a non-UUID id at a gated write site is a programming error,
    /// so this fails loudly rather than fabricate an id that would corrupt
    /// cross-configuration event identity.
    static func requireUuid(_ s: String, label: String) throws -> UUID {
        guard let u = UUID(uuidString: s) else {
            throw LocusKitError.invalidContent("\(label) is not a UUID: \(s)")
        }
        return u
    }

    static func validateNonEmpty(_ value: String, label: String) throws {
        if value.isEmpty {
            throw LocusKitError.invalidContent("\(label) must not be empty")
        }
    }
}
