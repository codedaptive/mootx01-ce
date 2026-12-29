import CryptoKit
import FactExtractionKit
import Foundation
import LocusKit
import SubstrateKernel

public extension GeniusLocusKit {
    /// The operational bitmap of an extracted fact: extractor class,
    /// assertion kind, confidence band, provisional, and bit 16 when the Jev
    /// judge decided it (`judgeSource`, default the local judge or none).
    static func factOperationalBitmap(
        kind: FactExtractorKind,
        assertion: FactAssertionKind,
        confidence: Double,
        judgeSource: FactJudgeSource = .local
    ) -> Int64 {
        let extractor: KGExtractorClass =
            kind == .foundationModel ? .foundationModel : .specializedModel
        let assertionKind: KGAssertionKind
        switch assertion {
        case .asserted: assertionKind = .asserted
        case .inferred: assertionKind = .inferred
        case .hypothesized: assertionKind = .hypothesized
        }
        let band: KGConfidenceBand
        switch confidence {
        case 0.95...: band = .certain
        case 0.80...: band = .high
        case 0.60...: band = .medium
        default: band = .low
        }
        var bitmap: Int64 = 0
        bitmap = BitField.writeField(
            Int64(extractor.rawValue), into: bitmap, shift: 0, width: 4)
        bitmap = BitField.writeField(
            Int64(assertionKind.rawValue), into: bitmap, shift: 4, width: 3)
        bitmap = BitField.writeField(
            Int64(band.rawValue), into: bitmap, shift: 10, width: 3)
        // Which judge decided the fact (KGFact bit 16), so audits and the truth
        // score can separate Jev-judged facts from on-device ones.
        if judgeSource == .jev { bitmap |= KGFact.judgedByJevMask }
        // Every extracted fact is stored provisional: the user accepts or
        // declines it. Manual facts never pass through here.
        return bitmap | KGFact.provisionalMask
    }
}
