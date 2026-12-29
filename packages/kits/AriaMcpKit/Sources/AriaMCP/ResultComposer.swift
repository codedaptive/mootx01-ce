// ResultComposer.swift
//
// The one shared result composer for every ARIA MCP return shape
// (ARIA_MCP_SPEC §8 composer invariant). Tools supply typed
// result data — CandidateRowData, ControlSignals, surface-specific
// records — and never rendered text; ResultComposer (this file and its
// ResultComposer+*.swift extensions) is the only code path
// that renders text payloads and builds structuredContent JSON, so
// text/structured parity holds by construction and a new retrieval
// technique cannot emit an off-contract payload.
//
// ## Shape coverage
//
// S2 — unranked memory rows (§11.5)
//   renderS2Listing(wing:room:rows:)
//   renderS2BatchGet(entries:resolved:requested:)
// S3 — full record hydration (§11.6)
//   renderS3Record(_:)
// S4 — fact rows (§11.7)
//   renderS4FactSearch(facts:)
//   renderS4FactTimeline(facts:)
// S5 — graph-edge rows (§11.8)
//   renderS5Edges(direction:edges:)
// S6 — tabular rows (§11.9)
//   renderS6Query(_:)
//   renderS6Stats(_:)
// Synthesis — grounded synthesis document (§11.4)
//   renderSynthesis(_:)
// Vague — two-tier vague recall (§11.2)
//   renderVagueRecall(summaries:originals:control:)
// Distilled — distilled recall with continuation lines (§11.2)
//   renderDistilledRecall(rows:control:)
// Federated — per-estate sections (§11.2)
//   renderFederatedRecall(estates:)
// Empty — zero-count header with optional hint (§11.1 rule 7)
//   renderEmptyS2Listing(wing:room:)
//
// ## Normalization rules (§11.1)
//
//   normalizeValue(_:) applies to S1/S2/S5 AND S4 field values:
//     - embedded CR, LF and CRLF → single space
//     - runs of Unicode White_Space → one space (trim leading/trailing),
//       decided per Unicode scalar
//     - literal U+00B7 middle-dot → '-'
//   S4 rows are normalised so one fact can never split a row and an
//   embedded separator can never add ghost columns. The dual-ended S4
//   parser in MinerEngine and ReviewLineParsing is retained as defence in
//   depth against unnormalized producers. S6 values are EXEMPT from
//   normalization — they use the S6 quoter.
//   The separator is ' · ' (space U+00B7 space); never occurs in S1/S2/S5/S4
//   values after normalization.
//
// ## Absent-field contract (fixed columns)
//
//   S1 and S2 have FIXED column counts (ARIA_MCP_SPEC §8.3):
//     S1 six cols: uuid · subject · bestSpan · sscFacts · eventTime · score
//     S2 five cols: uuid · subject · bestSpan · sscFacts · eventTime
//   An absent optional renders as '-' occupying its whole column.
//   A bestSpan byte-identical to subject (after normalization) renders '-'.
//   An absent sscFacts renders '-'.
//
// ## Structured content parity invariant (§8.9)
//
//   - One entry per rendered text row, same order, same cap.
//   - An optional field is ABSENT from the structured row when its text
//     column renders the placeholder ('-') — never null, never empty-string.
//   - Score absent on S2 surfaces.
//
// ## Conformance
//
//   ComposerConformanceTests proves the outputs over
//   Tests/Conformance/composer_fixtures.json.

import AriaMCPWire
import Foundation

// MARK: - ResultComposer

/// The shared result composer for all ARIA MCP return shapes (§8 composer
/// invariant). No instances — all methods are static.
///
/// One call to any render function emits BOTH the text payload and the
/// structuredContent JSON from the same typed intermediate, guaranteeing
/// parity by construction.
public enum ResultComposer {

    // MARK: - Separator constant

    /// The three-character S1/S2/S4/S5 field separator (space, U+00B7, space).
    static let sep = " \u{00B7} "

    // MARK: - Sensitivity redaction markers

    /// Subject-column redaction marker for provenance-restricted content.
    /// The subject is content-derived; restricted provenance sensitivity means
    /// the body's access control must not be bypassable through its summary.
    public static let restrictedMarker = "[sensitivity: restricted — content redacted]"

    /// Subject-column redaction marker for provenance-secret content.
    public static let secretMarker = "[sensitivity: secret — content access requires explicit grant]"

    /// Absence marker when a drawer carries no subject. Forwards to the
    /// single stored declaration in `ARIAServerConstants` (AriaMCPWire) so
    /// both the producer side (this file) and consumer-only targets that link
    /// only AriaMCPWire resolve one value; a copy-edit to `ARIAServerConstants`
    /// propagates automatically and the compiler enforces parity.
    public static var noSubjectMarker: String { ARIAServerConstants.noSubjectMarker }
}
