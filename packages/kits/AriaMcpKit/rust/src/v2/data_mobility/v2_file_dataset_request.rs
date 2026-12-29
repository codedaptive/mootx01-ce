//! `V2FileDatasetRequest`: the `moot_file_dataset` arguments.

use uuid::Uuid;

use serving_lib::JsonValue;

use super::V2DatasetSensitivity;

#[derive(Debug, Clone, PartialEq)]
pub struct V2FileDatasetRequest {
    pub name: String,
    pub location: String,
    pub columns: Option<Vec<JsonValue>>,
    pub rows: Option<Vec<JsonValue>>,
    pub csv_path: Option<String>,
    pub wing: Option<String>,
    pub sensitivity: Option<V2DatasetSensitivity>,
    pub estate_id: Option<Uuid>,
}
