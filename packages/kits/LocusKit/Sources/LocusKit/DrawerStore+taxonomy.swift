// DrawerStore+taxonomy.swift
//
// `taxonomy`: Wing-level projection, named distinctly from listWings because the diary layer
// extends the response shape with diary counts.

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
    /// Wing-level projection, named distinctly from listWings because
    /// the diary layer extends the response shape with diary counts.
    public func taxonomy() async throws -> [WingSummary] {
        try await listWings()
    }
}
