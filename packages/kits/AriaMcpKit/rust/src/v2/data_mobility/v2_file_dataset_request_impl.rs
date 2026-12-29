//! `impl V2FileDatasetRequest`: decode.

use serving_lib::JsonValue;
use crate::v2::codec::{optional_string, optional_uuid, strict_object, V2DecodeResult, V2InvalidArgument};

use super::decode_helpers::{optional_array, text};
use super::{V2DatasetSensitivity, V2FileDatasetRequest};

impl V2FileDatasetRequest {
    /// Decode order: the two arrays and the CSV path, which must
    /// be exactly one source, then the sensitivity, name and location.
    pub fn decode(value: &JsonValue) -> V2DecodeResult<Self> {
        let o = strict_object(value, ["name", "location", "columns", "rows", "csv_path", "wing", "sensitivity", "estate_id"])?;
        let columns = optional_array(o, "columns")?;
        let rows = optional_array(o, "rows")?;
        let csv_path = optional_string(o, "csv_path")?.map(str::to_owned);
        // The path names the exclusive pair; it renders as `$['rows','csv_path']`.
        if rows.is_none() && csv_path.is_none() {
            return Err(V2InvalidArgument::new("rows|csv_path", "Provide inline rows or csv_path."));
        }
        if rows.is_some() && csv_path.is_some() {
            return Err(V2InvalidArgument::new("rows|csv_path", "Provide exactly one of rows or csv_path."));
        }
        let sensitivity = match optional_string(o, "sensitivity")? {
            None => None,
            Some("normal") => Some(V2DatasetSensitivity::Normal),
            Some("elevated") => Some(V2DatasetSensitivity::Elevated),
            Some("restricted") => Some(V2DatasetSensitivity::Restricted),
            Some("secret") => Some(V2DatasetSensitivity::Secret),
            Some(_) => return Err(V2InvalidArgument::new("$.sensitivity", "sensitivity must be normal, elevated, restricted, or secret.")),
        };
        Ok(Self {
            name: text(o, "name")?, location: text(o, "location")?,
            columns, rows,
            csv_path, wing: optional_string(o, "wing")?.map(str::to_owned),
            sensitivity, estate_id: optional_uuid(o, "estate_id")?,
        })
    }
}
