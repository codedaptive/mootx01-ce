// context_synthesizer/context_document.rs
//
// The `ContextDocument` struct.

use serde::{Deserialize, Serialize};

/// Ephemeral context document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ContextDocument {
    pub summary: String,
    pub patterns: Vec<String>,
    pub success_rate: f32,
    pub average_reward: f32,
    pub recommendations: Vec<String>,
    pub key_insights: Vec<String>,
}
