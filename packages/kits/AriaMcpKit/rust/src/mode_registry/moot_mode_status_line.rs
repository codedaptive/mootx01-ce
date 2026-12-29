//! `MootMode::status_line`: the mode's line in the `moot_estate_status` modes section.

use super::MootMode;

impl MootMode {
    /// Status line for the `moot_estate_status` modes section.
    ///
    /// Format matches Swift mode registry statusLine exactly for byte-identity:
    ///   with variants:    "Recall [Auto|Rows|Answer]: contract"
    ///   without variants: "ModeName: contract"
    ///
    /// The separator is `: ` rather than an em-dash, to stay byte-identical with the Swift status line.
    pub fn status_line(&self) -> String {
        let variant_names = if *self == MootMode::Recall {
            vec!["Auto", "Rows", "Answer"]
        } else {
            vec![]
        };
        if variant_names.is_empty() {
            format!("{}: {}", self.raw_value(), self.contract())
        } else {
            format!("{} [{}]: {}", self.raw_value(), variant_names.join("|"), self.contract())
        }
    }
}
