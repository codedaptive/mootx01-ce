// derivation_receiver_contract.rs: one explicit receiver contract of the local deployment catalog.

use serde::{Serialize,Deserialize};

#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct DerivationReceiverContract {
    pub task_id:String, pub semantic_recipe_id:String, pub catalog_id:String,
    pub target_policy_revision:String, pub quality_profile_id:String,
    pub minimum_score:Option<f64>, pub lattice_depth:Option<usize>,
}
