// fdc_signatures.rs — FDC compact code signatures
//
// Compact v2 retains each code's label, alias, title, and article terms
// separately from inherited ancestor terms. Terms are concept IDs or stemmed
// surface forms. Classifier v4 applies source-specific weights in the matcher.

use serde::Deserialize;
use std::collections::{HashMap, HashSet};

/// One entry in compact FDCSignatures.json: a code and source-owned term lists.
#[derive(Debug, Deserialize)]
struct SignatureEntry {
    code: String,
    #[serde(default)]
    terms: Vec<String>,
    #[serde(default)]
    label_terms: Vec<String>,
    #[serde(default)]
    alias_terms: Vec<String>,
    #[serde(default)]
    title_terms: Vec<String>,
    #[serde(default)]
    article_terms: Vec<String>,
    #[serde(default)]
    ancestor_terms: Vec<String>,
}

#[derive(Debug, Default)]
pub struct FdcSignatureSources {
    pub label: HashSet<String>,
    pub alias: HashSet<String>,
    pub title: HashSet<String>,
    pub article: HashSet<String>,
}

/// The compact signatures file. Version is tracked for provenance.
#[derive(Debug, Deserialize)]
pub(crate) struct SignaturesFile {
    version: String,
    // source_weights is provenance; classifier weights are pinned in matcher code.
    codes: Vec<SignatureEntry>,
}

/// Parsed signatures include a broad recall set and source-owned evidence.
/// The version is surfaced so `Fdc::data_version()` can report it.
pub struct FdcSignatures {
    pub version: String,
    pub sig_terms: HashMap<String, HashSet<String>>,
    pub source_terms: HashMap<String, FdcSignatureSources>,
}

impl FdcSignatures {
    /// Deserialize from JSON bytes (the bundled FDCSignatures.json artifact).
    pub fn from_json(data: &[u8]) -> Option<Self> {
        Self::decode(data).map(Self::flatten)
    }

    /// Decode phase: serde decode of the raw artifact. Separate from `flatten` so the
    /// bundle timing attributes decode and flatten costs apart.
    pub(crate) fn decode(data: &[u8]) -> Option<SignaturesFile> {
        serde_json::from_slice(data).ok()
    }

    /// Flatten phase: flatten each entry into its recall set (`sig_terms`) and its
    /// source-owned sets (`source_terms`). A code that appears twice in the file
    /// keeps the later entry in both maps.
    pub(crate) fn flatten(file: SignaturesFile) -> Self {
        let mut sig_terms: HashMap<String, HashSet<String>> =
            HashMap::with_capacity(file.codes.len());
        let mut source_terms: HashMap<String, FdcSignatureSources> =
            HashMap::with_capacity(file.codes.len());
        for entry in file.codes {
            let code = entry.code;
            // Size the recall set up front. Growing it term by term rehashes the
            // large ancestor and article sets several times over.
            let total = entry.terms.len()
                + entry.label_terms.len()
                + entry.alias_terms.len()
                + entry.title_terms.len()
                + entry.article_terms.len()
                + entry.ancestor_terms.len();
            let mut recall: HashSet<String> = HashSet::with_capacity(total);
            recall.extend(entry.terms);
            recall.extend(entry.label_terms.iter().cloned());
            recall.extend(entry.alias_terms.iter().cloned());
            recall.extend(entry.title_terms.iter().cloned());
            recall.extend(entry.article_terms.iter().cloned());
            recall.extend(entry.ancestor_terms);
            sig_terms.insert(code.clone(), recall);
            source_terms.insert(
                code,
                FdcSignatureSources {
                    label: entry.label_terms.into_iter().collect(),
                    alias: entry.alias_terms.into_iter().collect(),
                    title: entry.title_terms.into_iter().collect(),
                    article: entry.article_terms.into_iter().collect(),
                },
            );
        }
        FdcSignatures {
            version: file.version,
            sig_terms,
            source_terms,
        }
    }
}
