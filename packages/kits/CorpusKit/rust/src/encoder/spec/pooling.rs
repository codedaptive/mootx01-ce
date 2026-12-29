// pooling.rs: `Pooling`, how the encoder collapses the token matrix into one vector.

use serde::{Deserialize, Serialize};

/// How the encoder collapses the token matrix into one vector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pooling {
    /// Attention-masked mean over the token positions.
    Mean,
    /// The first (`[CLS]`) position.
    Cls,
}
