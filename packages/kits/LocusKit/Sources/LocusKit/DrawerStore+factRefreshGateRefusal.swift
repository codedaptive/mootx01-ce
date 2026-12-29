// DrawerStore+factRefreshGateRefusal.swift
//
// `factRefreshGateRefusal`: The prefix of the `LocusKitError.invalidContent` text a fact refresh
// carries when the audit gate refuses it (`"<this>: <gate violation>"`).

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
    /// The prefix of the `LocusKitError.invalidContent` text a fact refresh
    /// carries when the audit gate refuses it (`"<this>: <gate violation>"`).
    /// Public so GeniusLocusKit can tell that refusal from the path's other
    /// `invalidContent` cases by prefix. Byte-identical to the Rust port's
    /// `FACT_REFRESH_GATE_REFUSAL`, so both ports match it.
    public static let factRefreshGateRefusal = "fact refresh rejected by audit gate"
}
