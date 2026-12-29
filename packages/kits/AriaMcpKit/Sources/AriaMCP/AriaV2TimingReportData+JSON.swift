import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

extension AriaV2TimingReportData {
    var json: JSONValue {
        .object([
            "since_ms": .integer(sinceMilliseconds),
            "watermark_ms": .integer(watermarkMilliseconds),
            "truncated": .bool(truncated),
        ])
    }
}
