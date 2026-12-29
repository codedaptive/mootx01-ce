import GeniusLocusKit
import ServingLib

/// One dispatch's `chest_diversity` override. Task-local
/// ownership prevents session bleed and keeps concurrently suspended Swift
/// calls independent, the same shape as `AriaV2Withheld`.
actor AriaV2ChestDiversityCall {
    /// `nil` = not given on this call, the estate preference decides;
    /// `true` / `false` = "on" / "off" was given and overrides it.
    var value: Bool?
    func configure(_ raw: JSONValue?) {
        switch raw {
        case .string("on"): value = true
        case .string("off"): value = false
        default: value = nil   // any other value is ignored, fail-open
        }
    }
}
