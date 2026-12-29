// lattice_scoring/lattice_score_result.rs — LatticeScoreResult, the `fdc-score.v2` artifact.

use super::{LatticeScore, LatticeScoreCoverage, LatticeScoreDisposition};
use serde::{Deserialize, Serialize};

/// The `fdc-score.v2` artifact. Its wire keys are the Swift property names,
/// so the four id fields carry an explicit `rename` to the `...ID` spelling.
/// Both ports decode each other's artifact (shared fixture
/// `GeniusLocusKit/Tests/Fixtures/adr032033/P10-fdc-score-artifact.json`).
/// Each `raw_score` is written in Swift `JSONEncoder`'s number form (`1`,
/// `1e-05`, never serde_json's `1.0`, `0.00001`): GeniusLocusKit encodes this
/// type through `DerivationIdentity::canonical_data_swift_numbers` (shared
/// fixture `P10-fdc-score-numbers.json`), so one score has one byte form and
/// one digest in both ports. Plain `serde_json` output of this type is not the
/// artifact form.
/// GeniusLocusKit's derivation receiver decodes this type from another
/// device's bytes: a field added here or to a nested type is classified in its
/// received JSON positions (dictionary, identifier, integer, text or number:
/// Rust `received_json`, Swift `ReceivedJSON`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatticeScoreResult {
    pub source_revision: String,
    #[serde(rename = "packageID")]
    pub package_id: String,
    #[serde(rename = "providerRecipeID")]
    pub provider_recipe_id: String,
    #[serde(rename = "catalogID")]
    pub catalog_id: String,
    #[serde(rename = "policyProfileID")]
    pub policy_profile_id: String,
    pub scores: Vec<LatticeScore>,
    pub coverage: LatticeScoreCoverage,
    pub disposition: LatticeScoreDisposition,
}
