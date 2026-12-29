// The v2 wire content kinds and their LocusKit values.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

public enum AriaV2MemoryKind: String, Sendable, Equatable, CaseIterable {
    case prose
    case code
    case transcript
    case list
    case structuredJSON = "structured_json"
    case imageCaption = "image_caption"

    var locusValue: ContentKind {
        switch self {
        case .prose: .prose
        case .code: .code
        case .transcript: .transcript
        case .list: .list
        case .structuredJSON: .structuredJSON
        case .imageCaption: .imageCaption
        }
    }
}
