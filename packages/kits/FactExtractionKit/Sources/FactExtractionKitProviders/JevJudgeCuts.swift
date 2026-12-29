import Foundation
import FactExtractionKit

/// The per-group cuts Jev's p(true) is compared against. Each cut is the
/// p(true) that maximises Youden's J (true positive rate + true negative rate
/// - 1) over the group's training facts, truth `true` positive and `false` /
/// `trivial` negative, the lowest such value on a tie; a fact is kept when
/// p(true) >= cut:
///
/// | group   | templates                                   | cut  |
/// |---------|---------------------------------------------|------|
/// | actions | the heads' actions family (5 templates)     | 0.89 |
/// | states  | the heads' states family (6 templates)      | 0.76 |
/// | fact    | every other template, both shapes           | 0.75 |
///
/// The actions and states families are the truth heads' template families.
/// Rust twin: `jev_cut`.
public enum JevJudgeCuts {
    /// A template group with its own cut.
    public enum Group: String, Sendable, Equatable, CaseIterable {
        case fact, actions, states
    }

    /// The actions family.
    public static let actions: Set<String> = ["event", "work_event", "routine", "commitment", "schedule"]
    /// The states family.
    public static let states: Set<String> = ["issue", "item_state", "tool_behavior", "project_status", "decision", "rule_policy"]

    /// The group of `template`: actions, states, else fact.
    public static func group(of template: String) -> Group {
        if actions.contains(template) { return .actions }
        if states.contains(template) { return .states }
        return .fact
    }

    /// The cut of `group` (the table above).
    public static func cut(_ group: Group) -> Double {
        switch group {
        case .actions: return 0.89
        case .states: return 0.76
        case .fact: return 0.75
        }
    }
}
