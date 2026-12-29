use crate::signal_read::{signal_underlying, SignalReadError};
use corpus_kit::CorpusContentEngine;
use corpus_kit_providers::wing_lexicon_store::WingLexiconDocument;
use locus_kit::drawer::Drawer;

pub(crate) fn wing_lexicon_documents_in(corpus: &CorpusContentEngine, eligible: &[Drawer])
    -> Result<Vec<WingLexiconDocument>, SignalReadError> {
    let records = crate::cohort_records::cohort_records(eligible, corpus)
        .map_err(signal_underlying)?;
    let mut output = Vec::new();
    for drawer in eligible {
        if let Some(record) = records.get(&drawer.id) {
            output.push(WingLexiconDocument { id: record.id.clone(), revision: record.revision,
                digest: record.digest.clone(), text: record.effective_dense_text().to_string(),
                raw_state: drawer.adjective_bitmap & 0x3f,
                raw_sensitivity: (drawer.adjective_bitmap >> 6) & 0x3f });
        }
    }
    Ok(output)
}
