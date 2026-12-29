// fdc_frame/fdc_entry.rs — FdcEntry, one code and its label.

use serde::Deserialize;

/// One FDC code and its label, as stored in FDCFrame.json.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct FdcEntry {
    /// The decimal classification code, e.g. "000", "006", "006.6".
    pub code: String,
    /// The heading text exactly as it appears in fdc.txt.
    pub label: String,
}
