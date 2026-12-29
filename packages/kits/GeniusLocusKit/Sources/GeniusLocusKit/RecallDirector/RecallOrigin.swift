import CorpusKit
import LocusKit

/// Whether a recall request originates from an external consumer or from
/// an internal system process.
///
/// Per B-10a (LOCUSKIT_SPEC.md § B-10a): only external-origin requests
/// may write recall-trace rows. Internal reads — maintenance, dreaming,
/// standing signals, recipes/lenses, migration, and benchmarks — MUST use
/// `.internal` so the reward pipeline learns from experience with users,
/// not from the system's own reflective reads.
///
/// All callers must supply this explicitly. The ARIA_MCP boundary is the
/// ONLY place that passes `.external`.
public enum RecallOrigin: Sendable {
    /// Request originates from an external consumer (human or outside AI)
    /// arriving through the ARIA access surface. May write recall-trace rows.
    case external
    /// Request originates from an internal system process. Must NOT write
    /// recall-trace rows. All non-ARIA callers pass this explicitly.
    case `internal`
}
