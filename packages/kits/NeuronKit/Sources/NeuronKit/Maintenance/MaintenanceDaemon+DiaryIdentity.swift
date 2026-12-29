// MaintenanceDaemon+DiaryIdentity.swift
//
// The diary agent name and wing of `MaintenanceDaemon` (MaintenanceDaemon.swift).

import Foundation
import EideticLib
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

extension MaintenanceDaemon {
    // MARK: - Pure helpers (deterministic)

    /// The agent name the cycle diary entries are filed under.
    static let agentName = "maintenance-daemon"

    /// The wing the cycle diary entries are filed under, following the
    /// `wing_<agentName>` convention DiaryEntry documents.
    static let diaryWing = "wing_maintenance-daemon"
}
