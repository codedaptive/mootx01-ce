// DrawerStore+DreamCyclePhase.swift
//
// `DrawerStore.DreamCyclePhase`: the phases a dream-cycle marker records.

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
    /// Dream-cycle bracket phase (A3). A dream
    /// cycle emits one `dreamStart` marker when it begins and one `dreamEnd`
    /// when it completes, both carrying the same session id, so CYCLE-dreamt
    /// time can be attributed from the audit log alone.
    public enum DreamCyclePhase: String, Sendable {
        case start = "dreamStart"
        case end   = "dreamEnd"
    }
}
