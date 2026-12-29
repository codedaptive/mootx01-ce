// DutyLogLine.swift

import GeniusLocusKit

func dutyLogLine(kind: DutyKind, paid: Int, refused: Int, skipped: Int, remaining: Int) -> String {
    "AriaResident duty \(kind.rawValue): \(paid) paid, \(refused) refused, \(skipped) skipped, \(remaining) remaining"
}
