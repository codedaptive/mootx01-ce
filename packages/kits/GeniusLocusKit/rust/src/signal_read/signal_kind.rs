// signal_read/signal_kind.rs — SignalKind, the family of stored signal a read names.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SignalKind { Dense, Centroid, Topic, Lexicon }
