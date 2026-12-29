// scriptRoomNames.swift
//
// Scripts a RecipeEstateReadsFake's `resolveNodeNames` from a room map.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import NeuronKit
@testable import CognitionKit
import CognitionKitTestSupport

/// Scripts GLK `resolveNodeNames` for an estate whose room nodes are `rooms`
/// (parent node id to room display name), all in `wing`: a known id resolves
/// to its names, an unknown id is absent from the answer.
func scriptRoomNames(_ reads: RecipeEstateReadsFake, rooms: [String: String], wing: String) async {
    await reads.scriptResolveNodeNames { _, ids in
        Dictionary(uniqueKeysWithValues: ids.compactMap { id in rooms[id].map { (id, (wing: wing, room: $0)) } })
    }
}
