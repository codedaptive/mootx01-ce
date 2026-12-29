import AriaMCPWire
import Foundation

// MARK: - Synthesis Document Data

/// Typed intermediate for the grounded synthesis document (§11.4).
public struct SynthesisData: Sendable {
    public let drawerCount: Int
    /// Normalized extracted cue terms; nil for whole-estate digest (no query: line).
    public let cueTerms: [String]?
    /// Plain prose summary paragraph (no label).
    public let summary: String
    /// Candidate section rows (rendered as S1 candidate block after summary).
    public let rows: [CandidateRowData]
    public let control: ControlSignals

    public init(drawerCount: Int, cueTerms: [String]? = nil,
                summary: String, rows: [CandidateRowData],
                control: ControlSignals = ControlSignals()) {
        self.drawerCount = drawerCount; self.cueTerms = cueTerms
        self.summary = summary; self.rows = rows; self.control = control
    }
}
