//! The result of an EideticLib lookup. Pure data: fields only, no methods.

use serde::{Deserialize, Serialize};

/// The lattice anchor returned by `eidetic_lib::lookup`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Anchor {
    /// The FDC code at the deepest depth supported by the evidence.
    /// Empty string for empty or whitespace-only input. `000` when the input
    /// has no specific match.
    pub code: String,

    /// The dominant concept's Wikidata Q-ID. For `Text` content, the
    /// highest-count Q-ID in the concept bag that supports the chosen code;
    /// when the code is `005` and a programming language is detected, the
    /// detected language's Q-ID replaces it. For non-empty `Code` content the
    /// code is always `005` and the Q-ID comes only from language detection.
    /// `None` when none of these yields a Q-ID, including empty or
    /// whitespace-only input.
    /// Explicit rename: the camelCase rule would produce `wikidataQid`.
    /// The key must stay `wikidataQID` to match the shared Anchor JSON shape.
    #[serde(rename = "wikidataQID")]
    pub wikidata_qid: Option<String>,

    /// Confidence packed into the substrate provenance
    /// confidence field's value set: 0=null, 16=low, 32=medium,
    /// 48=high, 56=verified.
    pub confidence: u8,

    /// The FDC signatures version that produced this answer. Lets
    /// callers record provenance per substrate invariant I-4.
    pub data_version: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchor_round_trips_through_json() {
        let anchor = Anchor {
            code: "547".to_string(),
            wikidata_qid: Some("Q11165".to_string()),
            confidence: 32,
            data_version: "0.1.0".to_string(),
        };
        let json = serde_json::to_string(&anchor).expect("serialize");
        let decoded: Anchor = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(decoded, anchor);
    }

    #[test]
    fn anchor_json_key_matches_swift_codable() {
        // The key is `wikidataQID`, not `wikidataQid`. The camelCase rule would produce the latter.
        let anchor = Anchor {
            code: "547".to_string(),
            wikidata_qid: Some("Q11165".to_string()),
            confidence: 32,
            data_version: "0.1.0".to_string(),
        };
        let json = serde_json::to_string(&anchor).expect("serialize");
        assert!(json.contains("\"wikidataQID\""), "JSON must use wikidataQID (capital QID) to match Swift: {json}");
        assert!(!json.contains("\"wikidataQid\""), "JSON must NOT use wikidataQid (lowercase id): {json}");
        let value: serde_json::Value = serde_json::from_str(&json).expect("parse JSON");
        let keys: std::collections::BTreeSet<_> = value.as_object().expect("object").keys().map(String::as_str).collect();
        assert_eq!(keys, ["code", "wikidataQID", "confidence", "dataVersion"].into_iter().collect());
    }
}
