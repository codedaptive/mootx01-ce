// MootManager+LexiconPayload.swift
//
// The `GET /api/lexicon` payload builder.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    /// Build the `GET /api/lexicon` payload: the ARIA grammar as static JSON.
    ///
    /// Enumerates AriaLexiconLib compile-time enums (Noun, Verb, Adjective) and the
    /// Acceptance matrix, then appends LatticeLib FDC metadata. No store access —
    /// all data is derived from compile-time constants, so this method never throws
    /// a StorageError and does not need the store to be started. Declared `async`
    /// for consistency with the rest of the payload surface (called from an actor).
    ///
    /// - Returns: A `LexiconPayload` ready for JSON encoding.
    public func lexiconPayload() async -> LexiconPayload {
        let nouns      = Noun.allCases.map(\.rawValue)
        let verbs      = Verb.allCases.map(\.rawValue)
        let adjectives = Adjective.allCases.map(\.rawValue)

        // Build the acceptance matrix: noun raw value → sorted array of accepted verb raw values.
        var acceptance: [String: [String]] = [:]
        for noun in Noun.allCases {
            acceptance[noun.rawValue] = Acceptance.verbs(for: noun).map(\.rawValue).sorted()
        }

        return LexiconPayload(
            nouns: nouns,
            verbs: verbs,
            adjectives: adjectives,
            acceptance: acceptance,
            fdcAvailable: fdc.isAvailable,
            fdcDataVersion: fdc.dataVersion,
            latticeVersion: LatticeLib.version
        )
    }
}
