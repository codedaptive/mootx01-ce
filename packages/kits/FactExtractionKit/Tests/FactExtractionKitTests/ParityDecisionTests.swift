import FactExtractionKitTestSupport
import Foundation
import Testing

@Test("a receipt's within_bar decides whether a port gap over the bar fails", arguments: [
    (Bool?.some(true), 0.02, 0.01, ParityDecision.overBar),
    (Bool?.some(false), 0.06433, 0.01, ParityDecision.reported),
    (Bool?.none, 0.02, 0.01, ParityDecision.overBar),
    (Bool?.some(true), 0.005, 0.01, ParityDecision.within),
    (Bool?.none, 0.005, 0.01, ParityDecision.within),
    (Bool?.some(false), 0.005, 0.01, ParityDecision.reported),
    (Bool?.some(false), Double.nan, 0.01, ParityDecision.reported),
    (Bool?.none, Double.nan, 0.01, ParityDecision.overBar),
    (Bool?.some(true), 0.01, 0.01, ParityDecision.within),
])
func parityDecisionFollowsWithinBar(withinBar: Bool?, gap: Double, bar: Double, expected: ParityDecision) {
    #expect(ParityDecision.of(withinBar: withinBar, gap: gap, bar: bar) == expected)
}

@Test("a package receipt's parity block decodes to within_bar and own_reference.max_abs", arguments: [
    (#"{"parity":{"within_bar":true,"own_reference":{"max_abs":0.006}}}"#,
     ReceiptParity(withinBar: true, ownMaxAbs: 0.006)),
    (#"{"parity":{"gate":false,"within_bar":false,"own_reference":{"max_abs":0.06432811481226147}}}"#,
     ReceiptParity(withinBar: false, ownMaxAbs: 0.06432811481226147)),
    (#"{"parity":{"bar":0.01,"ok":false,"own_reference":{"max_abs":0.0107}}}"#,
     ReceiptParity(withinBar: nil, ownMaxAbs: 0.0107)),
    (#"{"measured_peak_bytes":1024}"#,
     ReceiptParity(withinBar: nil, ownMaxAbs: nil)),
])
func receiptParityDecodesWithinBar(json: String, expected: ReceiptParity) throws {
    #expect(try ReceiptParity(json: Data(json.utf8)) == expected)
}

private let routerExport = #"{"members":{"fact_gliclass_fg_v35_s42":{"runtimes":{"coreai":{"coreai_vs_lab_max_abs_probability":0.0163},"candle":{"candle_vs_lab_max_abs_probability":0.005}}},"member_at_bar":{"runtimes":{"coreai":{"coreai_vs_lab_max_abs_probability":0.01}}}}}"#

@Test("a router member reads its runtime's gap from the router export unless its own receipt exists", arguments: [
    ("above the bar is false", String?.none, "fact_gliclass_fg_v35_s42", "coreai", ReceiptParity(withinBar: false, ownMaxAbs: 0.0163)),
    ("at the bar is true", String?.none, "member_at_bar", "coreai", ReceiptParity(withinBar: true, ownMaxAbs: 0.01)),
    ("below the bar is true", String?.none, "fact_gliclass_fg_v35_s42", "candle", ReceiptParity(withinBar: true, ownMaxAbs: 0.005)),
    ("no entry is nil", String?.none, "fact_gliclass_fg_v99_s1", "coreai", ReceiptParity(withinBar: nil, ownMaxAbs: nil)),
    ("an own receipt wins", #"{"parity":{"within_bar":true,"own_reference":{"max_abs":0.006}}}"#, "fact_gliclass_fg_v35_s42", "coreai",
     ReceiptParity(withinBar: true, ownMaxAbs: 0.006)),
    ("the coreai folder key selects the entry, not gliclass-coreai", String?.none, "fact_gliclass_fg_v35_s42", "gliclass-coreai",
     ReceiptParity(withinBar: nil, ownMaxAbs: nil)),
])
func routerMemberParityFollowsReceiptOrRouterExport(row: String, receipt: String?, member: String, runtime: String,
                                                    expected: ReceiptParity) throws {
    let parity = try ReceiptParity(receipt: receipt.map { Data($0.utf8) }, routerExport: Data(routerExport.utf8),
                                   member: member, runtime: runtime, bar: 0.01)
    #expect(parity == expected, "\(row)")
}
