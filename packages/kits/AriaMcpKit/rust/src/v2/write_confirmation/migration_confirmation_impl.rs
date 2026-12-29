//! The reply builders of `V2MigrationConfirmation`.
use serde_json::Value;

use super::json_fields::object;
use super::{V2MigrationConfirmation, V2WriteConfirmation};

impl V2MigrationConfirmation {
    /// `moot_migration_confirm`: `{status, discard_outcomes}`, the server's
    /// per-branch outcomes with each `branch_id` kept as the join key; the
    /// promoted and discarded id lists repeat what the call sent and go.
    pub fn confirm(_arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let mut receipt = object(server);
        receipt.retain(|key, _| key == "status" || key == "discard_outcomes");
        V2WriteConfirmation::new(receipt, "moot_migration_confirm completed.")
    }

    /// `moot_migration_run`: the computed benchmark (reports, rankings,
    /// disqualified and the winner's minted branch id) without
    /// `winner_plan_name`, a plan name the call sent.
    pub fn run(_arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let mut receipt = object(server);
        receipt.remove("winner_plan_name");
        V2WriteConfirmation::new(receipt, "moot_migration_run completed.")
    }
}
