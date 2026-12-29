// DrawerStore+everAcceptedExpungeRefusal.swift
//
// `everAcceptedExpungeRefusal`: The refusal reason `expungeGated` carries in
// `LocusKitError.disciplineViolation` when the target drawer was ever accepted (LOCUSKIT_SPEC §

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
    /// The refusal reason `expungeGated` carries in
    /// `LocusKitError.disciplineViolation` when the target drawer was ever
    /// accepted (LOCUSKIT_SPEC § S-3 protects the row). Public so the
    /// GeniusLocusKit remap can recognise the refusal, comparing the reason
    /// whole, and hand it on as the typed `VerbError.everAcceptedRefused`.
    /// Byte-identical to the Rust port's constant, so both ports match it.
    public static let everAcceptedExpungeRefusal = "S-3: a drawer that was ever accepted is never expunged"
}
