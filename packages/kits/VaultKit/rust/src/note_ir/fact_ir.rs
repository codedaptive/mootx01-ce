use serde::{Deserialize, Serialize};

/// One subject / predicate / object assertion riding a note.
///
/// `FactIR` is the IR-level representation of a knowledge-graph fact —
/// a KG fact in our substrate, a graph relation (entity → relationship →
/// entity) in programmatic external memory tools. The full-fidelity IR
/// carries facts as first-class data so a programmatic exporter's graph layer
/// survives the interchange boundary. Mapping facts to substrate nouns is
/// adapter/bridge territory; the IR only guarantees no fact is lost in transit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactIR {
    /// The assertion's subject — an entity name or identifier, verbatim
    /// from the producing tool.
    pub subject: String,

    /// The relationship between subject and object.
    pub predicate: String,

    /// The assertion's object — an entity name, identifier, or literal.
    pub object: String,

    /// Start of the assertion's validity window, when known, as an
    /// ISO8601 string in LocusKit's canonical format (consistent with
    /// `OccurredAt.iso8601`). `None` means "valid since unknown/always".
    #[serde(rename = "validFrom", default, skip_serializing_if = "Option::is_none")]
    pub valid_from: Option<String>,

    /// End of the assertion's validity window, when known, as an ISO8601
    /// string. `None` means "still valid / no recorded end".
    #[serde(rename = "validTo", default, skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<String>,

    /// Producer-reported confidence in [0, 1], when the source tool
    /// scores its assertions. `None` means unscored.
    /// `f64` is why `FactIR` (and therefore `NoteIR`) derives `PartialEq`
    /// but not `Eq` — float equality is partial by definition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<f64>,
}
