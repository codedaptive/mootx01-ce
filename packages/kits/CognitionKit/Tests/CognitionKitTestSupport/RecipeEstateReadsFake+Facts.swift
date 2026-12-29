// RecipeEstateReadsFake+Facts.swift
//
// The fake's fact verbs: each records its call, then answers from its script
// or throws FakeUnscripted.

import Foundation
import GeniusLocusKit
import LocusKit
import SubstrateML
import SubstrateTypes
import CognitionKit

extension RecipeEstateReadsFake {
    package func factsNearest(_ handle: EstateHandle, probe: FactProbe, limit: Int) async throws -> [FactVectorMatch] {
        calls.append("factsNearest: \(handle.estateUUID) \(probe) \(limit)")
        guard let nearest else { throw FakeUnscripted(verb: "factsNearest") }
        return try await nearest(handle, probe, limit)
    }

    package func factsMatchingText(_ handle: EstateHandle, text: String, limit: Int) async throws -> [FactLexicalMatch] {
        calls.append("factsMatchingText: \(handle.estateUUID) \(text) \(limit)")
        guard let matching else { throw FakeUnscripted(verb: "factsMatchingText") }
        return try await matching(handle, text, limit)
    }

    package func memoriesForFacts(_ handle: EstateHandle, factIDs: [String], limit: Int, now: Date) async throws -> [String: [FactMemoryMatch]] {
        calls.append("memoriesForFacts: \(handle.estateUUID) \(factIDs) \(limit) now: \(now.timeIntervalSince1970)")
        guard let memories else { throw FakeUnscripted(verb: "memoriesForFacts") }
        return try await memories(handle, factIDs, limit)
    }
}
