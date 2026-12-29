import Foundation

/// Where a fact chain stage switch's effective value came from: the estate
/// setting (`fact_extraction.threshold_mode`, `fact_extraction.judge`), the
/// installed package (the router config's `threshold_mode`, the judge
/// manifest's `default_switch`), or the default (`bins`, `off`) when neither
/// states one. Rust: `FactSettingSource`.
public enum FactSettingSource: String, Sendable, Equatable, CaseIterable {
    case setting, package, `default`
}
