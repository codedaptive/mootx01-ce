//! context-distill-lib: deterministic, model-free text distillation, the Rust port
//! of ContextDistillLib. Conformance-gated against the shared oracle vectors in
//! Tests/ContextDistillLibTests/Vectors/.
//! Callers supply reference-expansion limits and the compressor's Unix epoch
//! time in milliseconds; engines read neither settings files nor the clock.
//!
//! ## Modules
//! - [`atoms`] — Intent atomization: speaker turns, atoms, dependency closure.
//! - [`converter`] — Converter identity enum and its version strings.
//! - [`complete_content`] — Complete-form reducer (`CompleteFormV6`).
//! - [`passage_views`] — Order reducer and skim over distilled text.
//! - [`digest`] — Source digest, token estimate, enrichment-trailer split.
//! - [`distiller`] — Dispatch and output envelope (`ContextDistiller`).
//! - [`input`] — Input contract for the distillation algorithms.
//! - [`python_text`] — Python `str` and `re` semantics helpers.
//! - [`scanners`] — Hand-written scanners mirroring the Python patterns.
//! - [`selection`] — Intent-span selection, with and without a byte budget.
//! - [`shape`] — Record-shape classification (port of `record_shape_classifier.py`).
//! - [`terms`] — Term normalization: stopwords, stemming, query terms.
//! - [`learned_evidence_compression`] — Scorer-injected compression contract.
//!
//! ## No regex, no external ML
//! All pattern matching uses hand-written scanners mirroring Python Unicode
//! semantics. No regex crate, no external model weights.

pub mod atoms;
pub mod converter;
pub mod complete_content;
pub mod passage_views;
pub mod digest;
pub mod distiller;
pub mod input;
pub mod python_text;
pub mod scanners;
pub mod selection;
pub mod shape;
pub mod terms;

pub mod learned_evidence_compression;
