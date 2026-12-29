// fdc_runtime/fdc_impl.rs — Fdc's entry points over the bundle singleton.
//
// FILE SIZE: over 150 lines because it is one impl block (S-535).

use super::{get_bundle, Fdc, FdcContentKind, CLASSIFIER_VERSION};
use crate::fdc_semantic_ranker::{FdcSemanticCandidate, FdcSemanticDecision};

impl Fdc {
    pub const CLASSIFIER_VERSION: &'static str = CLASSIFIER_VERSION;

    /// Encode `text` to an FDC code. Nonempty text without defensible subject
    /// evidence returns `000`; None is reserved for empty input or unavailable
    /// bundled artifacts. Pure over the pinned artifacts.
    pub fn encode(text: &str) -> Option<String> {
        get_bundle().and_then(|b| b.matcher.encode(text))
    }

    /// Encode `text` and surface the dominant concept Q-ID.
    /// Returns (code, conceptQID). Returns (None, None) if artifacts unavailable.
    pub fn encode_anchor(text: &str) -> (Option<String>, Option<String>) {
        Self::classify_anchor(text, FdcContentKind::Text, true)
    }

    /// Non-recording variant of `encode_anchor`.
    ///
    /// Identical result to `encode_anchor` — the (code, conceptQID) pair is
    /// byte-for-byte the same. Novel tokens encountered during FDC concept-bag
    /// construction are NOT accumulated into `SHARED_NOVEL_CACHE` when this
    /// variant is used.
    ///
    /// Use this when `text` is user-supplied memory content that must not leak
    /// plaintext tokens into the pool pipeline — specifically the capture seam
    /// in `intake.rs` (`capture_with_mode`), where FDC classification runs
    /// before the capture write, so even rejected or empty-room captures would
    /// otherwise spill tokens to plaintext pool files.
    ///
    /// Delegates to `FdcMatcher::encode_anchor_no_record` →
    /// `build_encoder_bag_no_record` → `WordClassTableCache::word_class_no_record`
    /// (which skips the `SHARED_NOVEL_CACHE.record` call for novel tokens).
    pub fn encode_anchor_no_record(text: &str) -> (Option<String>, Option<String>) {
        Self::classify_anchor(text, FdcContentKind::Text, false)
    }

    /// Content-aware non-recording classification for capture and estate
    /// recalculation. Explicit code content anchors at FDC `005`; a recognized
    /// programming language supplies its pinned Wikidata Q-ID refinement.
    pub fn encode_anchor_for_content_no_record(
        text: &str,
        content_kind: FdcContentKind,
    ) -> (Option<String>, Option<String>) {
        Self::classify_anchor(text, content_kind, false)
    }

    /// True when the bundled artifacts loaded and the engine is ready.
    pub fn is_available() -> bool {
        get_bundle().is_some()
    }

    /// The bundled signatures version — the pinned-artifact version that
    /// produced an encode answer.
    pub fn data_version() -> &'static str {
        get_bundle()
            .map(|b| b.version.as_str())
            .unwrap_or("0.0.0-unavailable")
    }

    /// Deterministic semantic candidates from the bundled integer model.
    pub fn semantic_candidates(text: &str, limit: usize) -> Vec<FdcSemanticCandidate> {
        get_bundle()
            .map(|bundle| bundle.semantic_ranker.rank(text, limit))
            .unwrap_or_default()
    }

    /// Confidence-gated semantic hierarchy evidence used by classifier v4.
    pub fn semantic_decision(text: &str) -> Option<FdcSemanticDecision> {
        let bundle = get_bundle()?;
        bundle
            .semantic_ranker
            .hierarchy_decision(text, &bundle.frame)
    }

    pub fn semantic_model_version() -> &'static str {
        get_bundle()
            .map(|bundle| bundle.semantic_ranker.metadata.version.as_str())
            .unwrap_or("0.0.0-unavailable")
    }

    pub fn semantic_model_sha256() -> &'static str {
        get_bundle()
            .map(|bundle| bundle.semantic_ranker.metadata.model_sha256.as_str())
            .unwrap_or("unavailable")
    }

    fn classify_anchor(
        text: &str,
        content_kind: FdcContentKind,
        record_novel: bool,
    ) -> (Option<String>, Option<String>) {
        let Some(bundle) = get_bundle() else { return (None, None) };
        if text.trim().is_empty() { return (None, None) }
        if content_kind == FdcContentKind::Code {
            let qid = crate::fdc_code_language::detect_code_language(text)
                .map(|language| language.wikidata_qid.to_string());
            return (Some("005".to_string()), qid);
        }
        let (code, qid) = if record_novel {
            bundle.matcher.encode_anchor(text)
        } else {
            bundle.matcher.encode_anchor_no_record(text)
        };
        if code.as_deref() != Some("005") {
            return (code, qid);
        }
        let refined_qid = crate::fdc_code_language::detect_code_language(text)
            .map(|language| language.wikidata_qid.to_string())
            .or(qid);
        (code, refined_qid)
    }

    /// Composite estate recalculation floor covering algorithm and all pinned
    /// classifier artifacts.
    pub fn recalculation_version() -> String {
        match get_bundle() {
            Some(bundle) => format!(
                "classifier:{CLASSIFIER_VERSION}|frame:{}|lexicon:{}|signatures:{}|semantic:{}:{}",
                bundle.frame.frame_version,
                bundle.lexicon_version,
                bundle.version,
                bundle.semantic_ranker.metadata.version,
                bundle.semantic_ranker.metadata.model_sha256
            ),
            None => "fdc-unavailable".to_owned(),
        }
    }

    /// The LatticeLib library version string (`"1.0.0"`), pinned in lockstep with
    /// the other port's version constant.
    ///
    /// Distinct from `data_version()` (the pinned FDC signatures artifact version):
    /// this is the kit's own semantic release version, surfaced in the
    /// `/api/lexicon` `latticeVersion` field of the read-API.
    pub fn version() -> &'static str {
        "1.0.0"
    }

    /// Ancestor chain (root first, excluding `code` itself) for an FDC code,
    /// walked over the bundled frame's decimal hierarchy. Returns an empty
    /// `Vec` when the artifacts are unavailable or when `code` is the root
    /// "000".
    ///
    /// Delegates to `FdcFrame::ancestors` (already public on `FdcFrame`) —
    /// the math lives in LatticeLib, not in consumers. This façade allows
    /// consumers such as `corpus-kit-providers` to use the FDC ancestor chain
    /// without reaching past the runtime bundle into `FdcFrame` directly.
    ///
    /// # Arguments
    /// * `code` — An FDC decimal code, e.g. `"547.7"`.
    ///
    /// # Returns
    /// The ancestor chain root-first, e.g. `["000", "500", "540", "547"]`.
    pub fn ancestors(code: &str) -> Vec<String> {
        match get_bundle() {
            Some(b) => b.frame.ancestors(code),
            None => Vec::new(),
        }
    }

    /// Return the human-readable heading for an FDC code, or None when
    /// the code is absent from the frame or the artifacts are unavailable.
    ///
    /// Every code resolves to its OWN frame label — never an ancestor's.
    /// Sibling codes must stay distinguishable when listed together: the
    /// lattice address table shows runs of active siblings (651, 652, 657 …),
    /// and coarsening to a shared parent heading renders them as identical
    /// rows that read as duplicated data. Multi-term compound leaf labels
    /// (e.g. "683" → "Firearms + Locksmithing") are shown as-is.
    pub fn label(code: &str) -> Option<String> {
        if code.is_empty() {
            return None;
        }
        let bundle = get_bundle()?;
        bundle.frame.codes.iter()
            .find(|e| e.code == code)
            .map(|e| e.label.clone())
    }
}
