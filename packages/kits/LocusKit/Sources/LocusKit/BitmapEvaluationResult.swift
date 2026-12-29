import Foundation
import SubstrateML
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

/// The evaluator's result: the admitted rows and the count the default
/// sensitivity ceiling withheld. See `BitmapEvaluator`.
public struct BitmapEvaluationResult: Sendable {
    /// The ordered drawers admitted by the complete effective filter chain.
    public let rows: [Drawer]

    /// Rows excluded only by the default-injected sensitivity ceiling.
    ///
    /// This is zero when the caller supplied any sensitivity filter because
    /// the default ceiling is then not part of the effective filter chain.
    public let withheldBySensitivity: Int

    /// Creates a result whose `rows` are admitted by the effective filter
    /// chain and whose count covers only rows excluded by its default-injected
    /// sensitivity ceiling.
    public init(rows: [Drawer], withheldBySensitivity: Int) {
        self.rows = rows
        self.withheldBySensitivity = withheldBySensitivity
    }
}
