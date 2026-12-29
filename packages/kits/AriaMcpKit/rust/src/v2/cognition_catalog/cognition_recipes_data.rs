use genius_locus_kit::signal_read::SignalCapability;
use serde::Serialize;

use super::CognitionRecipeDescriptor;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CognitionRecipesData {
    pub recipes: Vec<CognitionRecipeDescriptor>,
    /// Published stored lanes; discovery never embeds a query or loads a model.
    pub signals: Vec<SignalCapability>,
}
