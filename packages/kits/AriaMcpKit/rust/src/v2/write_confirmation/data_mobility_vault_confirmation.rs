use serde_json::Value;

use super::json_fields::{object, sent};
use super::{V2DataMobilityConfirmation, V2WriteConfirmation};

impl V2DataMobilityConfirmation {
    /// `moot_vault_export`: the minted job id, its status, and the export scope
    /// only when the call omitted it (the server's default). The kind is the
    /// tool's and the vault path is the call's.
    pub fn vault_export(arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let mut kept = vec!["job_id", "status"];
        if !sent(arguments, "scope") {
            kept.push("scope");
        }
        V2WriteConfirmation::new(Self::keeping(&kept, server), launch_text("export", server))
    }

    /// `moot_vault_import`: the minted job id, its status and the vault's note
    /// count.
    pub fn vault_import(_arguments: &Value, server: &Value) -> V2WriteConfirmation {
        V2WriteConfirmation::new(Self::keeping(&["job_id", "status", "note_count"], server), launch_text("import", server))
    }

    /// `moot_vault_reconcile`: the vault and estate lists and counts the server
    /// read, and the import report when it applied; `applied` repeats the
    /// call's `apply` and goes.
    pub fn vault_reconcile(_arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let mut data = object(server);
        data.remove("applied");
        V2WriteConfirmation::new(data, "Vault reconciliation complete.")
    }
}

fn launch_text(kind: &str, server: &Value) -> String {
    format!("Vault {kind} job {} is running.", server.get("job_id").and_then(Value::as_str).unwrap_or(""))
}
