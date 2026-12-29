// The shared counts-upgrade vectors: loading, decoding and seeding them.
// Past 150 lines: the fixtures the counts-upgrade test files that read the shared vectors share; one setup file keeps them in one place.
use super::*;

pub(crate) const VECTORS_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../Tests/SharedVectors/retired_counts_upgrade_vectors.json"
);

// ─── Shared fixture ──────────────────────────────────────────────────────────

/// One fixture row. Explicit label mappings keep fixture spelling independent of
/// Rust Debug formatting; an empty reason represents an unpinned JSON null.
#[derive(Clone, Debug)]
pub(crate) struct Vector {
    pub(crate) name: String,
    pub(crate) model_id: String,
    pub(crate) model_version: String,
    pub(crate) counts: Vec<u8>,
    pub(crate) classification: String,
    pub(crate) reason: String,
}

impl Vector {
    pub(crate) fn key(&self) -> (String, String) {
        (self.model_id.clone(), self.model_version.clone())
    }

    /// The two classes the delete path removes: a stock retired frame at the exact key.
    pub(crate) fn is_owned(&self) -> bool {
        matches!(
            self.classification.as_str(),
            "OwnedRetiredRI" | "OwnedRetiredLSA"
        )
    }
}

/// Reads the fixture file. Panics with the path when the file is absent, so a missing
/// fixture is reported as a fixture problem rather than as a classifier failure.
pub(crate) fn load_vectors() -> Vec<Vector> {
    let text = std::fs::read_to_string(VECTORS_PATH)
        .unwrap_or_else(|error| panic!("shared fixture unreadable at {VECTORS_PATH}: {error}"));
    let root: serde_json::Value = serde_json::from_str(&text).expect("fixture is valid JSON");
    let entries = root
        .get("vectors")
        .and_then(|value| value.as_array())
        .expect("fixture has a `vectors` array");
    entries
        .iter()
        .map(|entry| {
            let field = |name: &str| -> String {
                entry
                    .get(name)
                    .and_then(|value| value.as_str())
                    .unwrap_or_else(|| panic!("vector lacks string field `{name}`: {entry}"))
                    .to_string()
            };
            Vector {
                name: field("name"),
                model_id: field("model_id"),
                model_version: field("model_version"),
                counts: decode_hex(&field("counts_hex")),
                classification: fixture_label(&field("classification")).to_string(),
                reason: entry
                    .get("reason")
                    .and_then(|v| v.as_str())
                    .map(fixture_label)
                    .unwrap_or("")
                    .to_string(),
            }
        })
        .collect()
}

/// Explicit shared lower-camel labels; unknown labels fail rather than silently drift.
pub(crate) fn fixture_label(label: &str) -> &'static str {
    match label {
        "ownedRetiredRI" => "OwnedRetiredRI",
        "ownedRetiredLSA" => "OwnedRetiredLSA",
        "preserved" => "Preserved",
        "mixed" => "Mixed",
        "stockRetiredRI" => "StockRetiredRI",
        "stockRetiredLSA" => "StockRetiredLSA",
        "currentGeneration" => "CurrentGeneration",
        "unsupportedIdentity" => "UnsupportedIdentity",
        "unsupportedFormat" => "UnsupportedFormat",
        "sentinel" => "Sentinel",
        "seedMismatch" => "SeedMismatch",
        "identityMismatch" => "IdentityMismatch",
        "malformedFrame" => "MalformedFrame",
        "referencesPresent" => "ReferencesPresent",
        _ => panic!("unknown fixture label {label}"),
    }
}

/// Strict hex decode: an empty string is the empty blob (the sentinel); anything
/// that is not an even run of hex digits is a fixture error.
pub(crate) fn decode_hex(text: &str) -> Vec<u8> {
    assert!(text.len() % 2 == 0, "counts_hex has odd length: {text}");
    assert!(
        text.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "counts_hex is not hex: {text}"
    );
    (0..text.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&text[index..index + 2], 16).expect("validated hex"))
        .collect()
}

/// The one fixture vector of an owned class at the exact retired key. Panics when the
/// fixture lacks it, which is a fixture problem.
pub(crate) fn stock<'a>(vectors: &'a [Vector], classification: &str, model_id: &str) -> &'a Vector {
    vectors
        .iter()
        .find(|v| {
            v.classification == classification
                && v.model_id == model_id
                && v.model_version == RETIRED_VERSION
        })
        .unwrap_or_else(|| {
            panic!("fixture has no {classification} vector at {model_id}@{RETIRED_VERSION}")
        })
}

/// Curate one independent fixture per key for simultaneous multirow tests. The
/// complete fixture intentionally repeats stock keys for negative variants; those
/// variants remain independently checked by the per-vector estate test.
pub(crate) fn unique_key_vectors() -> Vec<Vector> {
    let mut chosen = BTreeMap::new();
    for vector in load_vectors() {
        chosen.entry(vector.key()).or_insert(vector);
    }
    chosen.into_values().collect()
}

pub(crate) fn classification_variant(label: &str) -> corpus_kit::CorpusCountsUpgradeClassification {
    use corpus_kit::CorpusCountsUpgradeClassification::*;
    match label {
        "OwnedRetiredRI" => OwnedRetiredRI,
        "OwnedRetiredLSA" => OwnedRetiredLSA,
        "Preserved" => Preserved,
        "Mixed" => Mixed,
        _ => panic!("unknown classification {label}"),
    }
}

/// Seeds every vector through the owner, refusing a fixture whose keys collide. Two
/// vectors on one key cannot coexist in one estate, so the collision is named.
pub(crate) fn seed_all_vectors(est: &Estate, vectors: &[Vector]) {
    let mut seen: BTreeMap<(String, String), String> = BTreeMap::new();
    for vector in vectors {
        if let Some(previous) = seen.insert(vector.key(), vector.name.clone()) {
            panic!(
                "fixture keys collide: `{previous}` and `{}` both sit at {}@{}",
                vector.name, vector.model_id, vector.model_version
            );
        }
    }
    for vector in vectors {
        seed_counts(
            est,
            &vector.model_id,
            &vector.model_version,
            vector.counts.clone(),
        );
    }
}
