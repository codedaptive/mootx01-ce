// DrawerStore+encodeWorkerActor.swift
//
// `encodeWorkerActor`: Audit actor for encode-completion markers: the background encode drain
// worker, distinct from `capture`/`mcp_agent`/`dreaming_daemon`.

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
    /// Audit actor for encode-completion markers: the background encode
    /// drain worker, distinct from `capture`/`mcp_agent`/`dreaming_daemon`.
    public static let encodeWorkerActor = "encode_worker"
}
