import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

extension FactDerivationAdapter {
    /// The KGFact template mask for a typed candidate's canonical value
    /// (ADR-037): the template payload's library bit as a single-bit mask, or
    /// 0 when the value has no template payload, the payload predates template
    /// bits, or the bit is outside 0–62.
    static func templateBitmap(_ value: CanonicalFactValue) -> Int64 {
        value.templatePayload?.bit.flatMap { KGFact.templateBitmap(forBits: [$0]) } ?? 0
    }
}
