// NeuronKit+DistillationStopwords.swift
//
// The distillation stop list read by `NeuronKit.hmmFeatureExtractor` (HMMFeatureExtractor.swift).

import Foundation
import LatticeLib
import SubstrateML

extension NeuronKit {
    /// Function-word stop list for distillation feature extraction. Tokens in
    /// this set are NEVER emitted as ENT/REL features: they recur across an
    /// item's sentences (so they clear the recurrence threshold) but carry no
    /// topical signal — they are scaffolding, not "the words that matter". The
    /// HMM tagger tags many of them as nouns ("the"/"to"/"by" came back .noun),
    /// so the filter is applied independently of the tag.
    ///
    /// CONFORMANCE: this exact set is conformance-gated. Changing it changes
    /// distillation output and breaks the conformance vectors.
    static let distillationStopwords: Set<String> = [
        // articles & determiners
        "a", "an", "the", "this", "that", "these", "those", "each", "every",
        "all", "any", "some", "no", "such", "both", "either", "neither",
        "much", "many", "more", "most", "other", "another", "same", "own",
        // prepositions
        "of", "in", "on", "at", "to", "for", "with", "by", "from", "as",
        "into", "onto", "upon", "about", "above", "below", "under", "over",
        "between", "among", "through", "during", "before", "after", "since",
        "until", "without", "within", "against", "toward", "towards", "across",
        "behind", "beyond", "near",
        // conjunctions
        "and", "or", "but", "nor", "so", "yet", "if", "then", "than",
        "because", "although", "though", "while", "whereas", "unless",
        // pronouns
        "i", "me", "my", "mine", "we", "us", "our", "ours", "you", "your",
        "yours", "he", "him", "his", "she", "her", "hers", "it", "its",
        "they", "them", "their", "theirs", "who", "whom", "whose", "which",
        "what",
        // be / have / do / modals
        "is", "am", "are", "was", "were", "be", "been", "being", "has",
        "have", "had", "having", "do", "does", "did", "doing", "will",
        "would", "shall", "should", "can", "could", "may", "might", "must",
        // common adverbs / particles
        "not", "very", "too", "also", "just", "only", "even", "still",
        "again", "ever", "never", "now", "here", "there", "when", "where",
        "why", "how", "once", "up", "down", "out", "off", "back",
    ]
}
