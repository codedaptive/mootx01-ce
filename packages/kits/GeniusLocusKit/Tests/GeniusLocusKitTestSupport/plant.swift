import Foundation
import LocusKit
import SynapseKit
import SubstrateML
import SubstrateTypes
import GeniusLocusKit

@discardableResult
public func plant(
    _ content: String, kit: GeniusLocusKit, handle: EstateHandle, vectorStore: VectorStore
) async throws -> Drawer {
    let now = Date(timeIntervalSince1970: 1_700_000_000)
    let drawer = try await kit.capture(handle, CaptureFrame(
        content: content, channel: .typed, room: "review-ladder-tests",
        latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "review-ladder-tests",
        embeddingModelID: "minilm-v6", eventTime: now), now: now)
    try await vectorStore.addVector(itemID: drawer.id,
        engram: Fingerprint256(block0: 0xAAAA, block1: 0xBBBB, block2: 0xCCCC, block3: 0xDDDD),
        modelID: "minilm-v6", modelVersion: "1.0", filedAt: now)
    return drawer
}
