//! `ScannerMatch` constructors.

use super::scanner_match::ScannerMatch;

impl ScannerMatch {
    pub(super) fn new(start_cp: usize, end_cp: usize, chars: &[char]) -> Self {
        let full: String = chars[start_cp..end_cp].iter().collect();
        Self { start_cp, end_cp, groups: vec![Some(full)] }
    }

    pub(super) fn with_group(
        start_cp: usize,
        end_cp: usize,
        chars: &[char],
        group_start: usize,
        group_end: usize,
    ) -> Self {
        let full: String = chars[start_cp..end_cp].iter().collect();
        let group: String = chars[group_start..group_end].iter().collect();
        Self {
            start_cp,
            end_cp,
            groups: vec![Some(full), Some(group)],
        }
    }
}
