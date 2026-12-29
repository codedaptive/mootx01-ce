use crate::arctic_selector::ArcticHead;
use crate::ArcticMemberOutput;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

const OUTPUT_MISMATCH: &str = "selector output does not match its heads";

pub(super) fn standalone_output_columns(
    output: &ArcticMemberOutput,
    heads: &BTreeMap<String, ArcticHead>,
) -> Result<Vec<(String, Range<usize>)>, String> {
    if output.heads.len() != heads.len() {
        return Err(OUTPUT_MISMATCH.into());
    }
    let mut seen = BTreeSet::new();
    let mut columns = Vec::new();
    let mut end = 0;
    for entry in &output.heads {
        let head = heads.get(&entry.name).ok_or(OUTPUT_MISMATCH)?;
        let width = head.labels.len();
        let (Ok(start), Ok(stop)) = (usize::try_from(entry.columns[0]), usize::try_from(entry.columns[1])) else {
            return Err(OUTPUT_MISMATCH.into());
        };
        if !seen.insert(entry.name.as_str()) || usize::try_from(entry.width) != Ok(width) || start != end
            || stop.checked_sub(start) != Some(width)
        {
            return Err(OUTPUT_MISMATCH.into());
        }
        end = stop;
        columns.push((entry.name.clone(), start..stop));
    }
    if usize::try_from(output.width) != Ok(end) {
        return Err(OUTPUT_MISMATCH.into());
    }
    Ok(columns)
}

#[cfg(test)]
#[path = "standalone_output_columns_tests.rs"]
mod tests;
