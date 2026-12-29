// FactVectorHalves.swift
//
// A kg-fact carried as two span-store vectors (ADR fact-anchored candidate
// recall, Decision 1). Every active fact owns exactly two rows in
// SynapseKit's `vectors` table under the ACTIVE span encoder's model id:
//
//   item_id        = the fact id
//   vector_index 0 = the SUBJECT half: `fact.subject`
//   vector_index 1 = the BODY half:    `fact.predicate + " " + fact.object`
//   start_word 0, end_word = word count of the half's text (`Spanner.words`)
//   ext.cv         = the fact's source drawer id
//
// The rows go through the existing span API (`VectorStore.writeSpanVectors`),
// no new table. `ext.cv` is the drawer span rows' content version; on a fact
// row it carries the source drawer id beside the vectors instead. It has no
// staleness role here: a fact's subject, predicate and object never change
// under one id, so the rows can only be stale by MODEL (handled by bit 14 and
// encoder activation), never by content. Every read of drawer span rows
// passes an explicit list of drawer ids, so fact rows never surface as memory
// spans; the fact reads (`Verbs/FactVectorScoring.swift`) pass fact ids.
//
// Each half is encoded as ONE whole span with `encodeSpans` (the encoder's
// document prefix applies), with no spanner in front: a fact is one span.
//
// Debt mirrors the drawer span index exactly, on kg-fact operational bit 14
// (`KGFact.factVectorsIndexedFlag`, LocusKit):
//
//   - filed           → bit clear (masked on insert); the capture verb pays it
//                       inline when an encoder is registered, else it is owed;
//   - retired         → every LocusKit retire sets the bit on the retired
//                       row (the fact may hold rows under any encoder lane);
//                       the retire verb then deletes the rows and clears it;
//                       a retirement that could not reach the vector store
//                       (the extraction publication's replacement retire runs
//                       inside LocusKit) leaves it set, and the duty's
//                       retired-fact sweep deletes the rows and clears it;
//   - model activated → `EncoderModelStore.activate` clears the bit on every
//                       active fact, so the duty re-encodes under the new
//                       model.
//
// RETIRE RACING A WRITE. Every write path (the inline filing write and the
// duty / reindex batch) reads the fact as active, awaits the encoder, then
// writes the rows and sets bit 14. Actor reentrancy lets a retire land in
// that gap, and the retire verb's own steps (withdraw, delete the rows,
// clear the bit) are separate awaits too, so a write can land between the
// verb's delete and its clear, and the clear would then hide the new rows
// from the sweep. So every write, after setting the bit, re-reads the
// fact (`reclaimIfRetiredAfterWrite`): a fact retired by then has its rows
// deleted here, by the writer. A retire that commits after that re-read
// runs its delete after this write, so it deletes these rows itself.
//
import Foundation
import MootProductIdentity
import CorpusKit
import LocusKit
import OSLog
import SubstrateKernel
import SubstrateTypes
import SynapseKit

/// The two halves of a fact as the span store holds them.
enum FactVectorHalves {

    /// The texts the encoder sees, in `vector_index` order: the subject, then
    /// the predicate and object joined by one space.
    static func texts(of fact: KGFact) -> [String] {
        [fact.subject, fact.predicate + " " + fact.object]
    }

    /// The two span rows for `fact` from the encoder's vectors for
    /// `texts(of:)`, quantised to int8 with `Int8Vec.quantize` (the same
    /// quantisation the drawer span rows use). `vectors` must hold exactly
    /// two vectors, subject first.
    static func inputs(for fact: KGFact, vectors: [[Float]]) -> [SpanVectorInput] {
        let texts = texts(of: fact)
        return zip(texts, vectors).enumerated().map { index, pair in
            let (q, scale) = Int8Vec.quantize(pair.1)
            return SpanVectorInput(
                index: UInt32(index),
                int8: q,
                scale: scale,
                startWord: 0,
                endWord: Spanner.words(pair.0).count,
                // The source drawer id rides in the content-version slot; see
                // the file header for why it carries no staleness meaning.
                contentVersion: fact.sourceDrawerID)
        }
    }
}
