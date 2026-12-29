// intake/locus_drawer_content_source.rs — the GLK-owned LocusKit-backed corpus
// content source and its per-drawer record. Its `CorpusContentSource` impl
// lives in the `locus_drawer_content_source/` folder beside this file.

use corpus_kit::content::CorpusContentRecord;
use corpus_kit::content_digest;
use locus_kit::dataset_handle::DATASET_HANDLE_EMBEDDING_MODEL_ID;
use locus_kit::drawer_operational::ContentKind;
use locus_kit::estate::Estate;
mod corpus_content_source;

/// The GLK-owned LocusKit-backed content source.
///
/// COMPOSITION RULE: `CorpusContentSource` is declared by corpus-kit; GLK
/// owns this adapter; locus-kit never depends on corpus-kit. A Drawer's
/// content is immutable per ID (revisions are new drawers via lineage), so
/// every live drawer reports revision 1 with digest = sha256(content).
/// The estate verbs ARE the change stream — the polling feed is empty.
///
/// INDEX COMPOSITION: both lanes index the verbatim `content`.
/// The lexical lane's BM25 document is `content` plus the SSC facts
/// supplement the engine derives from `drawers.ssc_facts`
/// (`ssc_facts::lexical_supplement`); the dense lane reads the same verbatim
/// text. This is the one composition every estate indexes. The digest keys
/// on `drawer.content`.
pub struct LocusDrawerContentSource {
    estate: Estate,
}

impl LocusDrawerContentSource {
    pub fn new(estate: Estate) -> Self {
        LocusDrawerContentSource { estate }
    }

    /// The content record of one drawer row, or `None` when the row is not
    /// indexable content (empty, or a dataset handle). The single-id and the
    /// batched read share this, and so does `cohort_records` for an attached
    /// engine's rows already read, so all three answer the same record for a row.
    pub(crate) fn content_record(drawer: &locus_kit::drawer::Drawer) -> Option<CorpusContentRecord> {
        if drawer.content.is_empty()
            || drawer.content_kind() == ContentKind::Dataset
            || drawer.embedding_model_id == DATASET_HANDLE_EMBEDDING_MODEL_ID
        {
            return None;
        }
        // Both lanes index the verbatim content: `text` is the BM25 base and
        // `dense_composition_text: None` makes the engine reuse it for the
        // dense lane. The engine appends `ssc_facts::lexical_supplement` to
        // the BM25 document from the column the enrichment stage wrote before
        // the drawer was indexed (contract sheet §6). The digest keys on the
        // verbatim content.
        Some(CorpusContentRecord {
            id: drawer.id.clone(),
            revision: 1,
            digest: content_digest(&drawer.content),
            text: drawer.content.clone(),
            filed_at_millis: drawer.filed_at,
            dense_composition_text: None,
            ssc_facts: drawer.ssc_facts.clone(),
        })
    }
}
