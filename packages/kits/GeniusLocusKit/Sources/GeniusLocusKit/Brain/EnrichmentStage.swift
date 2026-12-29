import Foundation
import CorpusKit
#if canImport(NaturalLanguage)
import NaturalLanguage
#endif
import EideticLib
import LatticeLib

/// Pipeline-p2 categorizer stage.
///
/// Schema 19 role: computes the `ssc_facts` column value written at ingest.
/// The value is a bare comma-separated pair list (e.g. `"entity: louvre, place: paris"`)
/// stored in `drawers.ssc_facts`. The BM25 supplement reads from that column via
/// `SSCFacts.lexicalSupplement(_:)` — not by scanning the distilled text.
///
/// Primary path (Apple platforms): NLTagger `.nameType` (people, places,
/// organisations). The HMM word-class path runs when NaturalLanguage is
/// unavailable (the `#if canImport(NaturalLanguage)` guard) and when NLTagger
/// finds no named entity in the content.
///
/// Deterministic end to end on the word-class path (the Swift path without
/// NaturalLanguage or when NLTagger finds nothing): token
/// classification uses the HMM word-class baseline, anchoring uses the
/// bundled FDC canon, labels come from the shipped FDCFrame.
/// No clock, no locale, no network on that path. The NLTagger path depends on the
/// OS framework's model and is not pinned by this code.
///
/// The grammar-v1 `(*[ … ]*)` format is produced by `trailer(forContent:)` for
/// `ContextDistillLib` (inline distillation in the depth:distilled recall path).
/// `facts(forContent:)` returns the BARE pair list used for `ssc_facts`.
enum EnrichmentStage {

    /// At most this many facts per trailer — the oracle transforms averaged
    /// 2-3; six is the grammar's stated typical ceiling. Order of appearance
    /// in the content decides which nouns make the cut (deterministic).
    static let maxFacts = 6

    /// Nouns shorter than this never anchor (single letters and "ok"-class
    /// tokens produce junk FDC hits).
    static let minNounLength = 3

    /// Function words, conversational fillers, and evaluative adjectives that
    /// the word-class baseline sometimes admits as nouns. The list is pinned by
    /// the shared fixture `Tests/Fixtures/ssc_stoplist.json`; extending it bumps
    /// the pipeline version.
    static let stopwords: Set<String> = [
        // function words
        "the", "and", "but", "for", "nor", "not", "you", "your", "our", "their",
        "his", "her", "its", "they", "them", "this", "that", "these", "those",
        "was", "were", "are", "been", "being", "have", "has", "had", "with",
        "from", "into", "about", "some", "any", "all", "each", "what", "which",
        "who", "how", "when", "where", "why",
        // conversational fillers
        "yeah", "yes", "okay", "hey", "wow", "guess",
        // evaluative adjectives and generic nouns that produce junk FDC hits
        "good", "great", "nice", "sounds", "plan", "time", "new",
    ]

    /// Lowercases a frame label and truncates at the first comma: the
    /// trailer grammar separates PAIRS with commas, so a label-internal
    /// comma ("general works, books and libraries, …") would forge extra
    /// pairs. The first segment is the head term and the best token anyway.
    static func grammarSafe(_ label: String) -> String {
        label.lowercased()
            .split(separator: ",", maxSplits: 1, omittingEmptySubsequences: false)[0]
            .trimmingCharacters(in: .whitespaces)
    }

    /// Longest phrase length attempted by the multi-word pre-pass. The
    /// vendored label table tops out at ~5-word labels.
    static let maxPhraseWords = 5
}
