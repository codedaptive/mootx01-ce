//! `ReceivedDocument`: a type the receive entry point decodes, and its implementors.

use std::collections::BTreeMap;

use serde::de::DeserializeOwned;

use crate::derivations::{DerivationCoverage, DerivationResult, SourceByteRange};
use super::Document;

/// A type the receive entry point decodes. It names the received document it
/// is, so `check` knows that document's positions. A new received type
/// implements this. A field added to any received type, nested types included,
/// is classified here: a map field in `dictionary_positions`, an identifier in
/// `identifier_positions`, an integer in `integer_positions`, text in
/// `text_positions`, a real number in `number_positions` (the test
/// `received_document_position_tests` fails to compile until its field list
/// names the field).
pub(crate) trait ReceivedDocument: DeserializeOwned {
    const DOCUMENT: Document;
}

impl ReceivedDocument for DerivationResult { const DOCUMENT: Document = Document::Envelope; }
/// The `facts-v1` artifact. Fact objects are not a dictionary position: they
/// are read by named fields only.
impl ReceivedDocument for Vec<serde_json::Value> { const DOCUMENT: Document = Document::Facts; }
impl ReceivedDocument for lattice_lib::lattice_scoring::LatticeScoreResult { const DOCUMENT: Document = Document::LatticeScore; }
impl ReceivedDocument for (Option<String>, BTreeMap<String, DerivationCoverage>) {
    const DOCUMENT: Document = Document::RoutingSelections;
}
impl ReceivedDocument for (String, Vec<String>, SourceByteRange) { const DOCUMENT: Document = Document::TemplateSelection; }
