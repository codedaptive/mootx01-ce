use serde::{Deserialize, Serialize};

/// One ordered fragment of a note's body.
///
/// `kind` is an open string vocabulary; `"markdown"` is the default and the
/// only kind the Obsidian adapter produces.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    /// Open-vocabulary block type. `"markdown"` is the Obsidian shape.
    pub kind: String,

    /// Verbatim block text. Preserved unchanged across round-trips so
    /// `to_ir(from_ir(x)) == x` holds for the fields Obsidian represents.
    pub text: String,
}
