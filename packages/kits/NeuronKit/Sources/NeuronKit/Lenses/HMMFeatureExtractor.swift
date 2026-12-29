// HMMFeatureExtractor.swift
// Over 150 lines: `hmmFeatureExtractor` is one closure of about 100 lines, with the private `isYear` it calls.
//
// Production DistillationPipeline.FeatureExtractor backed by the deterministic
// HMM/Viterbi tagger from LatticeLib.
//
// Kept in its own file so the seam is visible and testable in isolation.
//
// Extraction rules (ALL deterministic — no randomness, no wall-clock):
//
//   ENT (entity):    noun-tagged tokens from LatticeLib.wordClass(_:tagger:.hmm,recordNovel:false)
//   REL (relation):  verb-tagged tokens
//   NUM (numerical): tokens where every character is an ASCII digit
//   TMP (temporal):  4-digit year tokens (YYYY) — the UAX #29 tokenizer
//                    splits "YYYY-MM-DD" on hyphens, so only the year component
//                    reaches this check; detected by a pure character-class scan
//
// The HMM path keeps results byte-identical across platforms (LatticeLib
// contract: the non-Apple HMM/Viterbi tagger is deterministic, cookbook §2.2).
//
// Properties:
//   - Tokenisation via Tokenizer.tokenize (UAX #29, conformance-gated).
//   - Noun/verb tagging via LatticeLib.wordClass(_:tagger:.hmm,recordNovel:false).
//     The recordNovel:false flag suppresses pool accumulation so memory-drawer
//     content never leaks to the plaintext pool pipeline. Tag results are
//     byte-identical to the recording path.
//   - docFrequency is 0 on every emitted feature — set by the pipeline.
//
// Layer discipline (B-1/B-2): pure function, no I/O, no state, no substrate.

import Foundation
import LatticeLib
import SubstrateML

// MARK: - Production HMM feature extractor

extension NeuronKit {

    /// Production FeatureExtractor backed by the LatticeLib HMM/Viterbi tagger.
    ///
    /// Tokenises the input with `Tokenizer.tokenize`, then classifies each token
    /// via `LatticeLib.wordClass(_:tagger:.hmm, recordNovel: false)`. Feature type dispatch:
    ///
    ///   `.entity`    — noun-tagged tokens (HMM says .noun)
    ///   `.relation`  — verb-tagged tokens (HMM says .verb)
    ///   `.numerical` — tokens whose every character is an ASCII decimal digit
    ///   `.temporal`  — 4-digit year tokens (YYYY); the UAX #29 tokenizer splits
    ///                  "YYYY-MM-DD" on hyphens so only the year component is
    ///                  classified TMP (pure character-class scan, no regex, no Date())
    ///
    /// The `.hmm` tagger choice is mandatory: it guarantees bit-identical output
    /// across platforms. The static word-class table
    /// fast-path inside `LatticeLib.wordClass` is cross-platform and table-resident
    /// tokens resolve identically; novel tokens fall through to the HMM and are also
    /// bit-identical. Using `.nlTagger` would break determinism (cookbook §2.2).
    ///
    /// `recordNovel: false` ensures memory-drawer text never reaches the pool
    /// pipeline — the extractor processes private estate content.
    ///
    /// `docFrequency` is 0 on every emitted feature — the pipeline computes the real
    /// value from the incidence matrix (Stage 2). Callers must not read `docFrequency`
    /// from this extractor's output before the pipeline has set it.
    public static let hmmFeatureExtractor: DistillationPipeline.FeatureExtractor = {
        content, featureType in
        // Tokenize the content string using the UAX #29 word-boundary tokeniser.
        // Empty content is a no-op (produce no features).
        let tokens = Tokenizer.tokenize(content)
        guard !tokens.isEmpty else { return [] }

        var results: [ExtractedFeature] = []

        switch featureType {

        case .entity:
            // ENT: tokens tagged .noun by the HMM tagger, minus function words.
            // The HMM path is mandatory for byte-identical output.
            //
            // recordNovel: false — the distillation extractor operates over
            // memory-drawer content that is private to the estate. Recording
            // novel tokens into the pool pipeline would leak plaintext memory
            // text to disk outside the estate's encryption/audit controls.
            // The tag result is identical (byte-for-byte) whether or not
            // recording is enabled; only the pool side effect is suppressed.
            for token in tokens {
                let lower = token.lowercased()
                // Drop function words: they recur but are scaffolding, and the
                // HMM tagger mis-tags several of them ("the"/"by") as nouns.
                if distillationStopwords.contains(lower) { continue }
                let wc = LatticeLib.wordClass(lower, tagger: .hmm, recordNovel: false)
                if wc == .noun {
                    // value = Snowball stem (groups migration/migrations into one
                    // df + one fingerprint bit); display = surface form for the
                    // factoid prose. The stemmer is deterministic.
                    results.append(ExtractedFeature(
                        type: .entity,
                        value: Stemmer.stem(lower),
                        docFrequency: 0,
                        display: lower
                    ))
                }
            }

        case .relation:
            // REL: tokens tagged .verb by the HMM tagger, minus function words.
            // recordNovel: false — same rationale as the ENT case above;
            // private memory content must not reach the pool pipeline.
            for token in tokens {
                let lower = token.lowercased()
                if distillationStopwords.contains(lower) { continue }
                let wc = LatticeLib.wordClass(lower, tagger: .hmm, recordNovel: false)
                if wc == .verb {
                    // value = stem (unifies migrate/migrates); display = surface.
                    results.append(ExtractedFeature(
                        type: .relation,
                        value: Stemmer.stem(lower),
                        docFrequency: 0,
                        display: lower
                    ))
                }
            }

        case .numerical:
            // NUM: tokens where every character is an ASCII decimal digit (0–9).
            // Pure character-class scan — no regex, no standard library numeric
            // parser (those are not deterministic across platforms for edge cases).
            for token in tokens {
                if !token.isEmpty && token.unicodeScalars.allSatisfy({ $0.value >= 48 && $0.value <= 57 }) {
                    results.append(ExtractedFeature(
                        type: .numerical,
                        value: token,
                        docFrequency: 0
                    ))
                }
            }

        case .temporal:
            // TMP: tokens that are a 4-digit year (YYYY — all ASCII digits, length 4).
            //
            // Note on ISO dates: the UAX #29 word-boundary tokenizer splits on
            // hyphens, so "2021-03-15" is tokenized as "2021", "03", "15" — three
            // separate tokens. The year component "2021" is classified TMP via the
            // 4-digit check. The sub-components "03" and "15" (2-digit) are NOT
            // classified as TMP. This is deterministic (UAX #29 conformance contract,
            // cookbook §2.2).
            //
            // Pure character-class scan — no Date(), no regex, no wall-clock.
            for token in tokens {
                if isYear(token) {
                    results.append(ExtractedFeature(
                        type: .temporal,
                        value: token,
                        docFrequency: 0
                    ))
                }
            }
        }

        return results
    }
}

// MARK: - Temporal token classifiers

/// Returns true iff `token` is a 4-digit year string (all ASCII digits, length exactly 4).
///
/// A 4-digit year is any token matching /[0-9]{4}/ with no other characters.
/// The check is a pure character-class scan without Date() or a regex engine.
private func isYear(_ token: String) -> Bool {
    let scalars = token.unicodeScalars
    guard scalars.count == 4 else { return false }
    return scalars.allSatisfy { $0.value >= 48 && $0.value <= 57 }
}

// Note: isISODate is not implemented because the UAX #29 word-boundary
// tokenizer splits "2021-03-15" into ["2021", "03", "15"] — a hyphenated
// date string is never presented as a single token. Year components are
// classified via isYear (4-digit check). This is the correct and conformant
// behavior; the token stream is the conformance contract.
