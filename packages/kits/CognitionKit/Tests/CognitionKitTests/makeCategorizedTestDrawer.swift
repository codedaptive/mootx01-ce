// makeCategorizedTestDrawer.swift
//
// A test drawer with a fixed id per index and the content kind, capture
// channel, sensitivity, UDC code and QID packed into its bitmaps and fields.

import Foundation
@testable import GeniusLocusKit
import LocusKit
import SubstrateTypes
@testable import CognitionKit

func makeCategorizedTestDrawer(
    _ index: Int,
    room: String,
    kind: ContentKind = .prose,
    channel: CaptureChannel = .typed,
    sensitivity: AdjectiveSensitivity = .normal,
    udc: String = "000",
    qid: String? = nil
) -> Drawer {
    Drawer(
        id: String(format: "00000000-0000-4000-8000-%012d", index),
        content: "", parentNodeId: room, addedBy: "test",
        filedAt: Date(timeIntervalSince1970: 1_800_000_000 + Double(index)),
        embeddingModelID: "test-v1",
        adjectiveBitmap: Int64(sensitivity.rawValue) << 6,
        operationalBitmap: Int64(channel.rawValue) | (Int64(kind.rawValue) << 6),
        udcCode: udc, wikidataQID: qid)
}
