// DrawerStore+installFactDerivationAcceptanceSource.swift
//
// `installFactDerivationAcceptanceSource`: Installs or replaces the acceptance source; nil clears
// it.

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
    /// Installs or replaces the acceptance source; nil clears it. Returns true iff
    /// a source is now installed. An in-flight operation keeps its own snapshot.
    @discardableResult
    public func installFactDerivationAcceptanceSource(_ source: (any FactDerivationAcceptanceSource)?) -> Bool {
        factDerivationAcceptanceSource = source
        return source != nil
    }
}
