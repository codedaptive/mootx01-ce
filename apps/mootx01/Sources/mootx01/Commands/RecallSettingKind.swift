// RecallSettingKind.swift
//
// RecallSettingKind: which recall setting a command addresses.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootEstateOpen

/// Which recall setting a command addresses.
enum RecallSettingKind: Sendable {
    case effort
    case candidatePick
}
