// DrawerStore+encodeCompleteVerb.swift
//
// `encodeCompleteVerb`: Audit verb for encode-completion markers (A2).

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
    /// Audit verb for encode-completion markers (A2). Sits beside the
    /// mutation verbs (`capture`, `mutate.*`, `withdraw`, `expunge`,
    /// `setSubject`) but is informational: it never changes a bitmap.
    public static let encodeCompleteVerb = "encodeComplete"
}
