// MootManager+ISO8601.swift
//
// ISO-8601 printing and parsing of timestamps.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    // MARK: - ISO-8601 formatting

    /// Print ISO-8601 UTC TEXT with PersistenceKit's ISO8601 codec: half-up
    /// millisecond rounding, proleptic Gregorian, clamped to years 0001-9999.
    /// ObserverSink's store text is specified to use this codec, so wire and
    /// stored text agree once ObserverSink prints with it.
    static func iso8601String(from date: Date) -> String {
        ISO8601.string(from: date)
    }

    /// Parse `DropboxMetricAggregate.lastMetricTs` text with PersistenceKit's
    /// ISO8601 reader (proleptic Gregorian) for comparison with event timestamps.
    /// Returns `nil` when the string cannot be parsed (e.g. empty or corrupt row).
    static func iso8601Date(from string: String) -> Date? {
        ISO8601.date(from: string)
    }
}
