//! The dataset and import reply builders of `V2DataMobilityConfirmation`, and
//! the key filter its other builders share.
use serde_json::{Map, Value};

use super::json_fields::{object, sent};
use super::{V2DataMobilityConfirmation, V2MaintenanceReply, V2WriteConfirmation};

impl V2DataMobilityConfirmation {
    /// `moot_file_dataset`: the minted dataset and handle ids, the column and
    /// row counts written, the signature status, and the sensitivity tier only
    /// when the call omitted it. The name, location and wing repeat the call's
    /// arguments.
    pub fn file_dataset(arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let mut kept = vec!["dataset_id", "handle_memory_id", "columns", "rows", "signatures"];
        if !sent(arguments, "sensitivity") {
            kept.push("sensitivity");
        }
        V2WriteConfirmation::new(Self::keeping(&kept, server), "Dataset filed.")
    }

    /// `moot_json_import`: the seed's counts, name and digest (read from the
    /// file) and the maintenance receipt, with `topics` only when the call
    /// omitted it; `id_map` only when the call sent `return_id_map: true`.
    pub fn json_import(arguments: &Value, server: &Value) -> V2WriteConfirmation {
        let mut data = import_data(arguments, server);
        if arguments.get("return_id_map") != Some(&Value::Bool(true)) {
            data.remove("id_map");
        }
        V2WriteConfirmation::new(data, format!("JSON seed import complete. {}", maintenance_text(server)))
    }

    /// `moot_palace_import`: the import's counts and its maintenance receipt,
    /// with `topics` only when the call omitted it.
    pub fn palace_import(arguments: &Value, server: &Value) -> V2WriteConfirmation {
        V2WriteConfirmation::new(import_data(arguments, server), format!("Palace import complete. {}", maintenance_text(server)))
    }

    /// `server`'s object with only the keys in `kept`.
    pub(super) fn keeping(kept: &[&str], server: &Value) -> Map<String, Value> {
        let mut data = object(server);
        data.retain(|key, _| kept.contains(&key.as_str()));
        data
    }
}

fn import_data(arguments: &Value, server: &Value) -> Map<String, Value> {
    let mut data = object(server);
    if let Some(maintenance) = data.get_mut("maintenance") {
        *maintenance = V2MaintenanceReply::receipt(maintenance, arguments, &["topics"]);
    }
    data
}

fn maintenance_text(server: &Value) -> String {
    V2MaintenanceReply::text(server.get("maintenance"))
}
