// One dispatch's withheld-by-sensitivity opt-in and count.

import GeniusLocusKit
import LocusKit
import ServingLib

/// One dispatch's opt-in and count. Task-local ownership prevents session bleed
/// and keeps concurrently suspended Swift calls independent.
actor AriaV2WithheldCall {
    var enabled = false
    var count: Int?
    func configure(_ value: JSONValue?) { enabled = value == .bool(true) }
    func record(_ value: Int) { if enabled { count = value } }
}
