import GeniusLocusKit
import Testing
@testable import AriaResident

@Suite struct DutyDebtSuffixTests {
    @Test(arguments: [
        (DutyDebtStatus(owed: 5, payable: 5, stopReason: nil), ""),
        (DutyDebtStatus(owed: 0, payable: 0, stopReason: nil), ""),
        (DutyDebtStatus(owed: 13961, payable: 0, stopReason: "no encoder"),
         ", lane off: no encoder"),
        (DutyDebtStatus(owed: 10, payable: 7, stopReason: nil), ", 7 payable"),
    ])
    func dutyDebtSuffixRows(row: (DutyDebtStatus, String)) {
        #expect(dutyDebtSuffix(row.0) == row.1)
        if row.0.owed == 13961 {
            #expect(dutyLogLine(kind: .spanEncode, paid: 0, refused: 0, skipped: 0, remaining: row.0.owed)
                + dutyDebtSuffix(row.0)
                == "AriaResident duty span-encode: 0 paid, 0 refused, 0 skipped, 13961 remaining, lane off: no encoder")
        }
    }
}
