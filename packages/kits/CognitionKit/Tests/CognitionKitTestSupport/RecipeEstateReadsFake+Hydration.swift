// RecipeEstateReadsFake+Hydration.swift
//
// The fake's hydrate verbs: each records its call, then answers from its
// script or throws FakeUnscripted.

import Foundation
import GeniusLocusKit
import LocusKit
import SubstrateML
import SubstrateTypes
import CognitionKit

extension RecipeEstateReadsFake {
    package func hydrate(_ handle: EstateHandle, ids: [String]) async throws -> [String: String] {
        calls.append("hydrate: \(handle.estateUUID) \(ids)")
        guard let bodies else { throw FakeUnscripted(verb: "hydrate") }
        return try await bodies(handle, ids)
    }

    package func hydrate(_ handle: EstateHandle, ids: [String], matchingFrame frame: LocusKit.RecallFrame, hydrationLevel: HydrationLevel) async throws -> [Drawer] {
        calls.append("hydrate(matchingFrame): \(handle.estateUUID) \(ids) \(frame) \(hydrationLevel)")
        guard let frameHydration else { throw FakeUnscripted(verb: "hydrate(matchingFrame)") }
        return try await frameHydration(handle, ids, frame, hydrationLevel)
    }
}
