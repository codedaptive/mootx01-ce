// brain/enrichment_stage/stopwords.rs — the categorizer's stop list.

/// Function words, conversational fillers, and evaluative adjectives the
/// word-class baseline sometimes admits as nouns. Pinned by
/// `Tests/Fixtures/ssc_stoplist.json`; extending it bumps the pipeline version.
pub(crate) const STOPWORDS: [&str; 55] = [
    // function words
    "the", "and", "but", "for", "nor", "not", "you", "your", "our", "their",
    "his", "her", "its", "they", "them", "this", "that", "these", "those",
    "was", "were", "are", "been", "being", "have", "has", "had", "with",
    "from", "into", "about", "some", "any", "all", "each", "what", "which",
    "who", "how", "when", "where", "why",
    // conversational fillers
    "yeah", "yes", "okay", "hey", "wow", "guess",
    // evaluative adjectives / generic nouns (measured corpus junk)
    "good", "great", "nice", "sounds", "plan", "time", "new",
];
