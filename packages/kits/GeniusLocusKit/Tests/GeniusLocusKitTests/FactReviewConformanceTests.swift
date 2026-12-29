import FactExtractionKit
import Foundation
import LocusKit
import Testing
@testable import GeniusLocusKit

/// Shared fact review vectors (contract 2.0.0 C17), run by both ports (Rust:
/// `rust/tests/fact_review_conformance_tests.rs`). The file's `description`
/// states what each section pins.
@Suite("FactReviewConformanceTests")
struct FactReviewConformanceTests {
    static var vector: [String: Any] {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/fact_review_v1.json")
        return try! JSONSerialization.jsonObject(with: Data(contentsOf: url)) as! [String: Any]
    }

    @Test("the duty stores every extracted fact provisional, beside its extractor, assertion and band")
    func operationalBitmap() {
        for item in Self.vector["operational_bitmap"] as! [[String: Any]] {
            let kind: FactExtractorKind = item["extractor_kind"] as! String == "foundation_model" ? .foundationModel : .specializedModel
            let assertion = FactAssertionKind(rawValue: item["assertion"] as! String)!
            let bitmap = GeniusLocusKit.factOperationalBitmap(kind: kind, assertion: assertion, confidence: item["confidence"] as! Double)
            #expect(bitmap == (item["bitmap"] as! NSNumber).int64Value, "\(item)")
            #expect(bitmap & KGFact.provisionalMask != 0)
        }
    }

    @Test("bit 16 is set exactly when the Jev judge decided the fact, and changes nothing else")
    func judgeSourceBit() {
        for confidence in [0.5, 0.75, 0.89, 0.97] {
            let local = GeniusLocusKit.factOperationalBitmap(kind: .specializedModel, assertion: .asserted,
                                                             confidence: confidence, judgeSource: .local)
            let jev = GeniusLocusKit.factOperationalBitmap(kind: .specializedModel, assertion: .asserted,
                                                           confidence: confidence, judgeSource: .jev)
            #expect(local & KGFact.judgedByJevMask == 0)
            #expect(jev == local | KGFact.judgedByJevMask)
            let fact = KGFact(id: "f", subject: "s", predicate: "p", object: "o", sourceDrawerID: "",
                              operationalBitmap: jev, filedAt: Date(timeIntervalSince1970: 0))
            #expect(fact.isJudgedByJev)
        }
    }


    @Test("a floor is stored and shown as the vector's text")
    func floorText() {
        for item in Self.vector["floor_text"] as! [[String: Any]] {
            #expect(GeniusLocusKit.factConfidenceFloorText(item["value"] as! Double) == item["text"] as! String, "\(item)")
        }
    }
}
