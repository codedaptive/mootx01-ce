// DrawerStore+hasFactDerivationAcceptanceSource.swift
//
// `hasFactDerivationAcceptanceSource`: Whether an acceptance source is currently installed.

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
    /// Whether an acceptance source is currently installed.
    public var hasFactDerivationAcceptanceSource: Bool { factDerivationAcceptanceSource != nil }
}
