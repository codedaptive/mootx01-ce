// fdc_frame.rs — FDC classification frame and decimal-string ancestry
//
// Ancestry is derived from the decimal string, NOT stored. Two regimes:
// integer-head Dewey positional hierarchy and decimal-tail per-segment
// hierarchy. Ancestry is not string-prefix based: which digit places are set
// decides the parent (see FdcFrame::decimal_parent).

use serde::Deserialize;

mod fdc_entry;
mod fdc_frame_impl;

pub use fdc_entry::FdcEntry;

/// The FDC frame: a versioned list of codes. Ancestry is computed from
/// the decimal strings, not stored. Matches FDCFrame.json schema.
#[derive(Debug, Clone, Deserialize)]
pub struct FdcFrame {
    /// Artifact version string (JSON key `frame_version`).
    #[serde(rename = "frame_version")]
    pub frame_version: String,
    /// All codes in the frame.
    pub codes: Vec<FdcEntry>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_parent_root_is_none() {
        assert_eq!(FdcFrame::decimal_parent("000"), None);
    }

    #[test]
    fn decimal_parent_units_set() {
        assert_eq!(FdcFrame::decimal_parent("006"), Some("000".to_owned()));
        assert_eq!(FdcFrame::decimal_parent("016"), Some("010".to_owned()));
    }

    #[test]
    fn decimal_parent_tens_set() {
        assert_eq!(FdcFrame::decimal_parent("010"), Some("000".to_owned()));
        assert_eq!(FdcFrame::decimal_parent("510"), Some("500".to_owned()));
    }

    #[test]
    fn decimal_parent_hundreds_set() {
        assert_eq!(FdcFrame::decimal_parent("100"), Some("000".to_owned()));
        assert_eq!(FdcFrame::decimal_parent("500"), Some("000".to_owned()));
    }

    #[test]
    fn decimal_parent_decimal_tail() {
        assert_eq!(FdcFrame::decimal_parent("006.6"), Some("006".to_owned()));
        assert_eq!(FdcFrame::decimal_parent("006.6.1"), Some("006.6".to_owned()));
    }

    #[test]
    fn ancestors_006_6() {
        let frame = FdcFrame { frame_version: "t".to_owned(), codes: vec![] };
        assert_eq!(frame.ancestors("006.6"), vec!["000", "006"]);
    }

    #[test]
    fn ancestors_root_empty() {
        let frame = FdcFrame { frame_version: "t".to_owned(), codes: vec![] };
        assert!(frame.ancestors("000").is_empty());
    }

    #[test]
    fn children_sorting() {
        let frame = FdcFrame {
            frame_version: "t".to_owned(),
            codes: vec![
                FdcEntry { code: "006".to_owned(), label: "".to_owned() },
                FdcEntry { code: "001".to_owned(), label: "".to_owned() },
                FdcEntry { code: "003".to_owned(), label: "".to_owned() },
            ],
        };
        let children = frame.children("000");
        let codes: Vec<&str> = children.iter().map(|e| e.code.as_str()).collect();
        assert_eq!(codes, vec!["001", "003", "006"]);
    }
}
