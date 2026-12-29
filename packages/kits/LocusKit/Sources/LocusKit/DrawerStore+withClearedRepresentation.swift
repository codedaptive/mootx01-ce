// DrawerStore+withClearedRepresentation.swift
//
// `withClearedRepresentation`: the content-derived NULLs every content write carries.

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
    private static let clearedRepresentationValues: [String: TypedValue] = [
        "ssc_facts": .null,
        "subject": .null,
        "subject_pipeline_version": .null,
        "subject_at": .null,
    ]

    /// Merge the content-derived NULLs into a content-writing UPDATE's
    /// value map. Caller values win on key collision by construction (no
    /// caller writes derived columns and content in one statement).
    static func withClearedRepresentation(
        _ values: [String: TypedValue]
    ) -> [String: TypedValue] {
        values.merging(clearedRepresentationValues) { caller, _ in caller }
    }
}
