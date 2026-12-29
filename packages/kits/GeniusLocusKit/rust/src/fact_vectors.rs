// fact_vectors.rs — a kg-fact carried as two span-store vectors, and the
// reads over them (ADR fact-anchored candidate recall, Decision 1).
//
// STORAGE. Every active fact owns exactly two rows in SynapseKit's `vectors`
// table under the ACTIVE span encoder's model id:
//
//   item_id        = the fact id
//   vector_index 0 = the SUBJECT half: `fact.subject`
//   vector_index 1 = the BODY half:    `fact.predicate + " " + fact.object`
//   start_word 0, end_word = word count of the half's text (`spanner::words`)
//   ext.cv         = the fact's source drawer id
//
// The rows go through the span API (`VectorStore::write_span_vectors`),
// no new table. `ext.cv` is the drawer span rows' content version; on a fact
// row it carries the source drawer id beside the vectors instead. It has no
// staleness role here: a fact's subject, predicate and object never change
// under one id, so the rows can only be stale by MODEL (handled by kg-fact
// bit 14 and encoder activation), never by content. Every read of drawer
// span rows passes an explicit list of drawer ids, so fact rows never surface
// as memory spans; the fact reads pass fact ids.
//
// Each half is encoded as ONE whole span with `encode_spans` (the encoder's
// document prefix applies), with no spanner in front: a fact is one span.
//
// Debt mirrors the drawer span index exactly, on kg-fact operational bit 14
// (`KGFact::FACT_VECTORS_INDEXED_FLAG`, LocusKit):
//
//   - filed           → bit clear (masked on insert); the filing verb
//                       (`add_kg_fact_with_id_origin_and_extraction`) pays it
//                       inline when an encoder is registered, else it is owed;
//   - owed            → the span-encode duty's fact batch pays it after the
//                       drawer batch (`run_fact_vector_batch`), and the
//                       reindex pass pays all of it (`encode_owed_fact_vectors`,
//                       or its paged form under a shared coordinator lock),
//                       which every import tail runs;
//   - retired         → every LocusKit retire sets the bit on the retired
//                       row (the fact may hold rows under any encoder lane);
//                       `withdraw_kg_fact` then deletes the rows and clears
//                       it; a retirement that could not reach the vector
//                       store (the extraction publication's replacement
//                       retire runs inside LocusKit) leaves it set, and the
//                       duty's retired-fact sweep deletes the rows and clears
//                       it;
//   - model activated → `EncoderModelStore::activate` clears the bit on every
//                       active fact, so the duty re-encodes under the new
//                       model.
//
// RETIRE RACING A WRITE. Every write path (the inline filing write and the
// duty / reindex batch) reads the fact as active, encodes, then writes the
// rows and sets bit 14, all within one `&self` borrow of the coordinator,
// which every caller holds behind its lock. So the retire verb
// (`withdraw_kg_fact`, whose delete and bit clear also run on the
// coordinator) cannot land between them. A retire through the LocusKit
// store directly (the extraction publication, or a caller holding the
// estate's `Arc<dyn DrawerStore>`) can, from another thread; it sets the
// bit and never clears it, so the write's own bit set lands on a retired
// holder the sweep deletes. Every write also re-reads the fact after setting
// the bit (`reclaim_if_retired_after_write`) and deletes the rows of a fact
// that retired meanwhile.
//
// READS. Which side is the probe is the meaning:
//
//   facts_nearest       a probe (text or vector)  vs every fact's two halves
//   facts_matching_text a text, BM25              vs every fact's search projection
//                                                   (the whole fact when it has none)
//   memories_for_facts  the same for many facts, one pass over the drawers
//   facts_like_fact     one fact's two halves     vs every other fact's halves
//
// A probe is scored against both halves alike; which half matched is
// reported, never used to route the search.
//
// SCORING (the conformance fixtures under
// Tests/Conformance/fact_vector_*.json pin it):
//
//   - a stored row used as a probe is dequantised: u_i = f32(q_i) * scale;
//     a `Vector` probe is used as given; a `Text` probe is the encoder's
//     `encode_query` vector;
//   - every score is `span_rerank::dot_query(u, q, scale)` of the probe
//     against the target row: Σ (u_i × q_i) × scale, f32, index order;
//   - a target row whose dimension differs from the probe's is skipped, and
//     a fact row whose vector_index is not 0 or 1 is not a half and is
//     skipped;
//   - pairs are visited fact-half-major: for each fact half in vector_index
//     order, for each drawer span (or other fact half) in index order; the
//     best replaces the running best only when STRICTLY greater, so the
//     lowest fact half, then the lowest span index, wins a tie;
//   - results sort by score descending, then id ascending in the byte order
//     of the stored id string; then the first `limit` are returned.
//
// VISIBILITY reuses the existing reads, never a new gate: a fact is visible
// when `recall_kg_facts` returns it (active facts); a drawer is visible when
// the estate's default LocusKit recall returns it (currently believed,
// default sensitivity ceiling: normal and elevated visible, restricted and
// secret withheld). A drawer's span rows count only while its bit 27
// (`SPAN_INDEXED`) is set, because a content write clears the bit before the
// old rows are replaced.
//
// The model whose rows are read is the registered span encoder's, or, with
// no encoder registered, the estate's active `encoder_models` row.

mod background_pass;
mod encode_fact_halves;
#[cfg(test)]
mod encode_fact_halves_tests;
mod encode_owed_fact_vectors;
mod end_deferred_fact_vectors;
mod fact_half;
mod fact_lexical_match;
mod fact_memory_match;
mod fact_probe;
mod fact_vector_batch_result;
mod fact_vector_batch_prep;
mod fact_vector_inputs;
mod fact_vector_match;
mod fact_vector_page;
mod fact_vector_pass;
mod fact_vector_pass_steps;
mod fact_vector_texts;
mod fact_vector_writes;
mod fact_write_chunk_probe;
mod facts_for_memory_at;
mod facts_like_fact;
mod facts_matching_text;
mod facts_nearest;
mod inline_write;
mod memories_for_fact_at;
mod memories_for_facts_at;
mod prepare_fact_vector_batch;
mod read_helpers;
mod reclaim_and_delete;
mod retired_fact_sweep;
mod retired_fact_sweep_page;
mod run_fact_vector_batch;
mod scoring;
mod storage_failure;
mod write_fact_vector_batch;
mod write_fact_vectors;

pub use fact_half::FactHalf;
pub use fact_lexical_match::FactLexicalMatch;
pub use fact_memory_match::FactMemoryMatch;
pub use fact_probe::FactProbe;
pub use fact_vector_batch_result::FactVectorBatchResult;
pub use fact_vector_match::FactVectorMatch;
pub use fact_vector_page::FactVectorPage;
pub use fact_vector_pass::FactVectorPass;
pub use fact_vector_texts::fact_vector_texts;
pub use retired_fact_sweep_page::RetiredFactSweepPage;
pub(crate) use retired_fact_sweep::RetiredFactSweep;
pub(crate) use encode_fact_halves::{encode_fact_halves, FactHalves};
pub(crate) use fact_vector_batch_prep::FactVectorBatchPrep;
