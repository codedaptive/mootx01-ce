import Foundation

/// The judge stage switch, `fact_extraction.judge` or a judge manifest's
/// `default_switch` (`on` or `off`). Rust: `FactJudgeSwitch`.
public enum FactJudgeSwitch: String, Sendable, Equatable, CaseIterable {
    case on, off
}
