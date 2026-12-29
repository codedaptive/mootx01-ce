use crate::Anchor;

/// The anchor mapping both lookups use. Callers pass `Fdc::data_version()`,
/// which builds the FDC bundle. Tests pass a fixture to check the mapping
/// without the build (S-326).
pub(crate) fn anchor_from_encoded(
    (code, qid): (Option<String>, Option<String>),
    data_version: &str,
) -> Anchor {
    match code {
        None => {
            // The encoder returns no code only for empty or whitespace-only
            // input; that gives the empty anchor at confidence 0.
            Anchor {
                code: String::new(),
                wikidata_qid: None,
                confidence: 0,
                data_version: data_version.to_string(),
            }
        }
        Some(c) => {
            // FDC carries no calibrated confidence score; a resolved code
            // is reported at `medium` (32 in the provenance confidence
            // value set: 0=null, 16=low, 32=medium, 48=high, 56=verified).
            Anchor {
                code: c,
                wikidata_qid: qid,
                confidence: 32,
                data_version: data_version.to_string(),
            }
        }
    }
}

#[cfg(test)]
mod anchor_from_encoded_tests;
