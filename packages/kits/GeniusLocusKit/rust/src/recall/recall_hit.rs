// RecallHit: one drawer returned by the scored recall path, with its span text.

use locus_kit::drawer::Drawer;

use crate::recall::{RecallEvidencePath, RecallScoreVector};

/// A single drawer returned by the scored recall path, with score
/// decomposition and evidence provenance.
#[derive(Debug, Clone)]
pub struct RecallHit {
    /// The drawer's stable row identifier.
    pub id: String,
    /// The hydrated drawer. None if the drawer was not found in the estate
    /// (e.g. a BM25/vector hit whose row was tombstoned).
    pub drawer: Option<Drawer>,
    /// Evidence lanes that contributed this hit.
    pub sources: Vec<RecallEvidencePath>,
    /// Score decomposition across all evidence lanes.
    pub score: RecallScoreVector,
    /// Human-readable explanation lines. UnionBest hits carry the
    /// `recall_explainer` block (`sources:`, `score:`, `mode: … | scoring: …`,
    /// `why:`) plus a `denseSignals:` line when the dense lane voted; Hybrid and
    /// CorpusOnly hits carry the sorted source raw values; the locus-only
    /// fallbacks carry `["locusBitmap"]`.
    pub explanation: Vec<String>,
    /// The span rerank hit for this drawer (best span index, word bounds, cosine
    /// and lexical rank under the active encoder), when the UnionBest span stage
    /// scored it (contract sheet §8). None for every other lane and for drawers
    /// with no span rows under the active model; `span_text()` cuts the evidence
    /// snippet from the bounds when present (sheet §9).
    pub span_hit: Option<crate::span_rerank::SpanRerankHit>,
}

impl RecallHit {
    /// The best span's text in the hydrated drawer content, computed on demand
    /// for a rendered row (S-493 item 3). None when the hit has no drawer or no
    /// span hit, when the span's content version does not match the content
    /// (so bitmap-only hydration, whose content is empty, gives None), or when
    /// the bounds fall outside the content's words; the caller then falls back.
    pub fn span_text(&self) -> Option<&str> {
        let drawer = self.drawer.as_ref()?;
        let span = self.span_hit.as_ref()?;
        crate::span_content_version::span_text(
            &drawer.content,
            span.best_span_start,
            span.best_span_end,
            &span.content_version,
        )
    }
}
