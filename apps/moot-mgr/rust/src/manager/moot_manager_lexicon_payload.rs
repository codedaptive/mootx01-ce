use super::MootManager;

impl MootManager {
    // MARK: - Lexicon payload (GET /api/lexicon)

    /// Build the `GET /api/lexicon` payload: the ARIA grammar vocabulary and
    /// LatticeLib metadata as a JSON document, built on each call.
    ///
    /// Sourced entirely from `aria-lexicon-lib` compile-time enum definitions and
    /// `lattice-lib` runtime state (the FDC fields through the manager's `LatticeFdc`)
    /// — this builder is infallible and requires no store access.
    pub fn lexicon_payload(&self) -> crate::api_payloads::LexiconPayload {
        use aria_lexicon_lib::{Noun, Verb, Adjective, accepted_verbs};

        let nouns: Vec<String> = Noun::ALL.iter().map(|n| n.as_str().to_string()).collect();
        let verbs: Vec<String> = Verb::ALL.iter().map(|v| v.as_str().to_string()).collect();
        let adjectives: Vec<String> = Adjective::ALL.iter().map(|a| a.as_str().to_string()).collect();

        // Build the acceptance matrix: noun wire string → sorted accepted verb strings.
        // BTreeMap gives sorted JSON key order, the same order `encode_sorted` writes.
        let mut acceptance: std::collections::BTreeMap<String, Vec<String>> = std::collections::BTreeMap::new();
        for noun in Noun::ALL.iter() {
            let mut verb_strs: Vec<String> = accepted_verbs(*noun)
                .iter()
                .map(|v| v.as_str().to_string())
                .collect();
            verb_strs.sort();
            acceptance.insert(noun.as_str().to_string(), verb_strs);
        }

        crate::api_payloads::LexiconPayload {
            nouns,
            verbs,
            adjectives,
            acceptance,
            fdc_available: self.fdc.is_available(),
            fdc_data_version: self.fdc.data_version(),
            lattice_version: lattice_lib::Fdc::version().to_string(),
        }
    }
}
