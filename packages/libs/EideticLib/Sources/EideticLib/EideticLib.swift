// EideticLib.swift
//
// The deterministic text-to-anchor utility. Pass a term to
// EideticLib.lookup; get back an Anchor with an FDC code, the
// dominant concept's Wikidata Q-ID, a confidence, and the FDC
// signatures version that produced the answer.
//
// lookup grounds a term through LatticeLib's FDC encoder
// (FDC.encodeAnchor): the text is canonicalized to a concept bag
// and matched against the pinned FDC signatures. Network is never
// consulted; determinism is guaranteed against the pinned FDC
// artifacts bundled in LatticeLib.

/// The EideticLib module surface. Stateless from the caller's
/// perspective.
public enum EideticLib {

    /// The module version.
    public static let version: String = "0.1.0"

    // LatticeLib's FDC runtime parses the pinned lexicon, frame and
    // signatures once per process. EideticLib holds no classification
    // data; lookup delegates to FDC.encodeAnchor.
}
