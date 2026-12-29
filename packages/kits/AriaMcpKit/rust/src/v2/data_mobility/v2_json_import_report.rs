//! `V2JsonImportReport`: the receipt of a JSON import.

use std::collections::BTreeMap;

use uuid::Uuid;

use super::V2MaintenanceReport;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2JsonImportReport { pub seed_name: String, pub drawers_written: u64, pub facts_written: u64, pub tunnels_created: u64, pub enqueued_for_encode: u64, pub subjects_provided: u64, pub subjects_debt: u64, pub seed_sha256: String, pub id_map: Option<BTreeMap<String, Uuid>>, pub maintenance: Option<V2MaintenanceReport> }
