// Intent-atom layer (distill_plus_converter.py): the scoring stopword set read by normalizedTerms and queryTerms.

import Foundation

// MARK: - SCORING_STOPWORDS
// Mirrors SCORING_STOPWORDS in distill_plus_converter.py.
let scoringStopwords: Set<String> = {
    let stop: Set<String> = [
        "really", "very", "quite", "actually", "basically",
        "literally", "honestly", "frankly", "anyway", "please",
    ]
    let extra: Set<String> = [
        "a", "an", "the", "and", "as", "at", "be", "been", "being", "by", "for", "from", "in",
        "of", "on", "or", "that", "this", "to", "was", "were", "with", "you",
        "your", "we", "our", "they", "their", "it", "its", "i", "my", "me",
    ]
    return stop.union(extra)
}()
