use genius_locus_kit::signal_read::SignalSelector;
use uuid::Uuid;

use serving_lib::JsonValue;

/// Every non-estate argument is decoded to its frozen schema type before a
/// lower adapter can see it.  Camel-case lens keys are deliberately retained.
#[derive(Debug, Clone, PartialEq)]
pub enum V2RecallLensValue {
    String(String),
    Integer(usize),
    Bool(bool),
    Uuid(Uuid),
    Array(Vec<JsonValue>),
    Signal(SignalSelector),
    /// `moot_recall_composed`'s whole argument object, decoded at admission
    /// by `composed_recall_arguments::decode_config` and held under the key
    /// `composed`.
    Composed(Box<cognition_kit::composed_recall::ComposedRecallConfig>),
}
