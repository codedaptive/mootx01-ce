//! `ExchangeExport`: a decoded exchange document, corpus name plus notes.

use crate::note_ir::NoteIR;

/// A decoded external memory-tool export: corpus name + entries as
/// canonical notes.
///
/// The name is corpus-level metadata (it identifies the source palace,
/// not any one note), so it rides beside the notes; `corpus_projection`
/// consumes both halves to rebuild an `ExternalCorpus`.
#[derive(Debug, Clone, PartialEq)]
pub struct ExchangeExport {
    /// Human-readable corpus name, verbatim from the export's `name`.
    pub name: String,
    /// One `NoteIR` per export entry, sorted by `stable_source_key`
    /// (the `VaultAdapter` deterministic-order contract).
    pub notes: Vec<NoteIR>,
}
