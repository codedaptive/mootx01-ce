// InstallCommand+StalePlaintextDeclarationError.swift
//
// Why install could not replace a stale plaintext declaration.

import ArgumentParser
import AriaMCP
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import MootInstallerCore
import MootEstateOpen
import MootProductIdentity

extension InstallCommand {
    /// Why install could not replace a stale plaintext declaration. Provision
    /// and manifest failures have different recovery instructions and key custody.
    enum StalePlaintextDeclarationError: Error, Equatable, Sendable, CustomStringConvertible {
        /// No key was provided, so the encrypted manifest was not attempted.
        case provisionFailed(String)
        /// A key was provided and kept, but the encrypted manifest write failed.
        case manifestWriteFailedKeyKept(String)
        case manifestWriteFailedWithoutKey(String)

        var description: String {
            switch self {
            case let .provisionFailed(detail):
                return "could not provide a key while clearing a stale --no-encrypt choice in the estate manifest: \(detail). Pass --no-encrypt if plaintext was intended."
            case let .manifestWriteFailedKeyKept(detail):
                return "could not clear a stale --no-encrypt choice in the estate manifest: \(detail). The encrypted manifest was not written; the estate's key was kept, and running `mootx01 install` again does not make another."
            case let .manifestWriteFailedWithoutKey(detail):
                return "could not clear a stale --no-encrypt choice in the estate manifest: \(detail). The estate was not switched to encrypted; no key was provided, and running `mootx01 install` again retries."
            }
        }
    }
}
