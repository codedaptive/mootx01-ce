import Foundation

/// Which judge decided a stored candidate. A candidate no judge decided (no
/// judge stage, or every judge declined) is `local`: the on-device chain's
/// confidence stands. Rust twin: `fact_extraction_kit::FactJudgeSource`.
public enum FactJudgeSource: String, Codable, Equatable, Sendable {
    /// The on-device judge, or no judge.
    case local
    /// The cloud Jev judge (TypeSafe `jev-latest`).
    case jev
}
