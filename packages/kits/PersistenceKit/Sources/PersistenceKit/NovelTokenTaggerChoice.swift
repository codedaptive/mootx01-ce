// NovelTokenTaggerChoice.swift
//
// Estate-creation-time selection of the novel-token tagger. This choice is
// fixed at estate creation and cannot be changed on an existing estate.
//
// Design notes:
//   - HMM is the default and the conformance baseline.
//     The HMM tagger is deterministic, integer-scored, and byte-identical
//     across both ports (shared test vectors).
//   - NLTagger is an Apple-only advanced option that uses Apple's
//     NaturalLanguage framework. It typically produces higher accuracy
//     for English novel tokens on Apple hardware, but it is NOT available
//     outside the Apple ecosystem and its output is NOT cross-platform
//     deterministic. An estate tagged with NLTagger cannot be federated
//     with an HMM-tagged estate without re-tagging all content. Nothing in
//     the sync path checks this; the caller must keep such estates apart.
//
// Federation constraint (caller duty):
//   An estate created with `.nlTagger` produces novel-token classifications
//   that differ from `.hmm` estates. Federating (syncing rows between)
//   an NLTagger estate and an HMM estate will produce term-set mismatches
//   that corrupt concept-bag recall. The check that would refuse such a sync
//   is not implemented; it is tracked in docs/decisions/SYNC_GO_LIVE.md.
//   Until it exists, advanced users who select `.nlTagger` must not federate
//   that estate with non-Apple or HMM-configured estates.
//
// `.nlTagger` needs Apple's NaturalLanguage framework, so a non-Apple build
// cannot select it.

import Foundation

/// The novel-token tagger to use for this estate.
///
/// Selected at estate creation time. Cannot be changed after creation.
///
/// ``hmm`` is the default and the correct choice for all cross-platform and
/// federated deployments. ``nlTagger`` is an Apple-only advanced opt-in for
/// single-device estates where federation with non-Apple estates is not required.
public enum NovelTokenTaggerChoice: Sendable, Hashable, Codable {
    /// Deterministic HMM/Viterbi tagger — the default and cross-port baseline.
    ///
    /// An integer-scored 3-state Hidden Markov Model that produces bit-identical
    /// results on every platform (Apple and non-Apple). Novel
    /// tokens not found in the static word-class table are classified by the HMM.
    /// This is the safe, federable choice.
    case hmm

    /// Apple NaturalLanguage `NLTagger` — an advanced Apple-only opt-in.
    ///
    /// Uses Apple's `NLTagger` with `.lexicalClass` for novel-token classification.
    /// Typically higher accuracy than the HMM for English on Apple hardware.
    ///
    /// CONSTRAINTS (read before selecting):
    ///   1. Apple-only. This option is invalid on non-Apple platforms
    ///      (no `NaturalLanguage` framework). Code that creates an estate with
    ///      this option on a non-Apple host will receive a compile-time or
    ///      runtime error (depending on the path).
    ///   2. Not cross-platform deterministic. NLTagger output varies by OS
    ///      version and is not expected to match the HMM.
    ///   3. Federation-incompatible. An NLTagger-tagged estate CANNOT be
    ///      safely federated with an HMM-tagged estate without full content
    ///      re-tagging. No code enforces this; the caller must not mix estate types
    ///      in a sync group.
    case nlTagger
}

extension NovelTokenTaggerChoice {
    /// The cross-port default: HMM is available everywhere, deterministic,
    /// and the baseline for all conformance tests.
    public static let `default`: NovelTokenTaggerChoice = .hmm
}
