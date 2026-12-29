//! `DatasetFileInput`: the decoded request of the v2 dataset file seam.

use serving_lib::JsonValue;

/// Typed request record for the v2 lower seam; its receipts are the
/// `Dataset*Snapshot` types beside it. Request and receipts deliberately
/// carry decoded values rather than legacy tool arguments or rendered text.
pub struct DatasetFileInput<'a> {
    pub name: &'a str,
    pub location: &'a str,
    pub columns: Option<&'a [JsonValue]>,
    pub rows: Option<&'a [JsonValue]>,
    pub csv_path: Option<&'a str>,
    pub wing: Option<&'a str>,
    pub sensitivity_raw: i64,
    pub now_millis: i64,
}
