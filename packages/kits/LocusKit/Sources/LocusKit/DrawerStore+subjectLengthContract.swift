// DrawerStore+subjectLengthContract.swift
//
// `subjectLengthContract`: The subject length contract (characters).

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
    /// The subject length contract (characters). One capped sentence in
    /// the AI-facing register — the bound that keeps every contact-sheet
    /// row's context cost near-uniform.
    public static let subjectLengthContract = 120
}
