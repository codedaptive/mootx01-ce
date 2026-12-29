// makeTestDrawer.swift
//
// A test drawer with fixed defaults for every field a test does not name.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import CognitionKit

func makeTestDrawer(
    id: String = UUID().uuidString,
    content: String = "content",
    parentNodeId: String = "study",
    filedAt: Date = Date(timeIntervalSince1970: 1_800_000_000),
    eventTime: Date? = nil,
    embeddingModelID: String = "test-v1",
    provenance: Int64 = 0,
    adjectiveBitmap: Int64 = 0,
    operationalBitmap: Int64 = 0,
    udcCode: String = "0"
) -> Drawer {
    Drawer(id: id, content: content, parentNodeId: parentNodeId, addedBy: "alice",
           filedAt: filedAt, eventTime: eventTime, embeddingModelID: embeddingModelID,
           provenance: provenance, adjectiveBitmap: adjectiveBitmap,
           operationalBitmap: operationalBitmap, udcCode: udcCode)
}
