// delta_feature_extractor/display_for_delta_type.rs
//
// `Display` for `DeltaType`: writes its wire form.

use super::DeltaType;

impl std::fmt::Display for DeltaType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
