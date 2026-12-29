@testable import MootManager

/// Payload facts that build no FDC bundle, the twin of Rust's `FakeFdc`.
struct FakeFDCFacts: FDCFacts {
    /// The label returned for every code, including nil when no label is needed.
    var fixedLabel: String? = nil

    /// Return the configured label without consulting the bundled taxonomy.
    func label(for code: String) -> String? { fixedLabel }
    /// Report available artifacts without loading them.
    var isAvailable: Bool { true }
    /// A fixed version independent of the bundled artifacts.
    var dataVersion: String { "fake" }
}
