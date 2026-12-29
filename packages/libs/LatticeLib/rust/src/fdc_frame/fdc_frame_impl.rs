// fdc_frame/fdc_frame_impl.rs — FdcFrame's JSON load and decimal-string ancestry.

use super::{FdcEntry, FdcFrame};

impl FdcFrame {
    /// Deserialize from JSON bytes (the bundled FDCFrame.json artifact).
    pub fn from_json(data: &[u8]) -> Option<Self> {
        serde_json::from_slice(data).ok()
    }

    /// The immediate parent of a code, or None for the root "000" (and for
    /// any string that is not a well-formed FDC code).
    ///
    /// Two ancestry regimes:
    ///
    /// Regime 2 — decimal tail present: drop the last ".segment".
    ///   parent("006.6") = "006"
    ///   parent("006.6.1") = "006.6"
    ///
    /// Regime 1 — 3-digit integer head, Dewey positional hierarchy:
    ///   units place set (d3 != '0'): parent zeroes the units
    ///     parent("006") = "000"
    ///   tens place set, units zero: parent zeroes the tens
    ///     parent("010") = "000"
    ///   hundreds only: parent is root
    ///     parent("100") = "000"
    ///   root has no parent:
    ///     parent("000") = None
    pub fn decimal_parent(code: &str) -> Option<String> {
        // Regime 2: decimal tail present.
        if let Some(last_dot) = code.rfind('.') {
            return Some(code[..last_dot].to_owned());
        }

        // Regime 1: 3-digit integer head.
        let chars: Vec<char> = code.chars().collect();
        if chars.len() != 3 || !chars.iter().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let d1 = chars[0];
        let d2 = chars[1];
        let d3 = chars[2];
        let zero = '0';

        if d3 != zero {
            // Units place occupied: parent zeroes the units.
            return Some(format!("{}{}0", d1, d2));
        }
        if d2 != zero {
            // Tens place occupied, units zero: parent zeroes the tens.
            return Some(format!("{}00", d1));
        }
        if d1 != zero {
            // Hundreds only: parent is the root.
            return Some("000".to_owned());
        }
        // code == "000": root has no parent.
        None
    }

    /// All codes whose immediate parent is `node` (one level below in the
    /// FDC hierarchy). Returned sorted lexicographically for deterministic output.
    pub fn children(&self, node: &str) -> Vec<&FdcEntry> {
        let mut children: Vec<&FdcEntry> = self.codes
            .iter()
            .filter(|e| Self::decimal_parent(&e.code).as_deref() == Some(node))
            .collect();
        children.sort_by(|a, b| a.code.cmp(&b.code));
        children
    }

    /// All ancestors of `code`, root first, excluding `code` itself.
    /// Pure function of the decimal string.
    /// ancestors("006.6") == ["000", "006"]
    /// ancestors("000") == []
    pub fn ancestors(&self, code: &str) -> Vec<String> {
        let mut chain: Vec<String> = Vec::new();
        let mut current = code.to_owned();
        while let Some(parent) = Self::decimal_parent(&current) {
            chain.push(parent.clone());
            current = parent;
        }
        chain.reverse();
        chain
    }
}
