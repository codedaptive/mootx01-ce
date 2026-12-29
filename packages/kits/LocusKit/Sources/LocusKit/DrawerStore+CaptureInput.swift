// DrawerStore+CaptureInput.swift
//
// `CaptureInput`: a prepared drawer and its supersession intent.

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
    /// Prepared drawer and the frame's supersession intent. The optional
    /// lineage stays separate from the drawer's generated fallback so a named
    /// predecessor can supply its lineage without losing an explicit mismatch.
    internal struct CaptureInput: Sendable {
        let drawer: Drawer
        var priorID: String? = nil
        var lineageID: LineageID? = nil
    }
}
