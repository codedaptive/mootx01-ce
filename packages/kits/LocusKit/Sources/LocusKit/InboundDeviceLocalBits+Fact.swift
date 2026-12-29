import Foundation
import PersistenceKit
import SubstrateTypes

extension InboundDeviceLocalBits {
    static func fact(_ values: [String: TypedValue]) throws -> [String: TypedValue] {
        guard let incoming = try readable(values["operationalBitmap"]) else { return values }
        let retired = !DeclaredStateRaws.isCurrentlyBelieved((bits(values["adjectiveBitmap"]) ?? 0) & 0x3F)
        return echo(values, retired ? incoming | KGFact.factVectorsIndexedFlag
                                    : incoming & ~KGFact.factVectorsIndexedFlag)
    }
}
