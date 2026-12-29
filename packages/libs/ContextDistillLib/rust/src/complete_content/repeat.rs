//! The repeated-line transform.

use crate::python_text::is_python_whitespace;
use std::collections::HashMap;
use super::counter::Counter;
use super::expansion_result::ExpansionResult;
use super::repeat_legend::REPEAT_LEGEND;
use super::reference_expansion_limits::ReferenceExpansionLimits;
use super::decimal::decimal_prefix;
use super::expand_refs::expand_refs;
use super::fences::fence_step;
use super::gated::gated;
use super::lines::lines;

pub(super) fn repeat(
    source: &str,
    count: &Counter<'_>,
    limits: ReferenceExpansionLimits,
) -> Result<ExpansionResult, String> {
    if source.contains("[[TSREF:") {
        return Ok(ExpansionResult {
            text: source.into(),
            error: None,
        });
    }
    let ls = lines(source);
    let mut fence = None;
    let mut groups: Vec<(&str, Vec<usize>)> = Vec::new();
    let mut group_indexes: HashMap<&str, usize> = HashMap::new();
    for (i, line) in ls.iter().enumerate() {
        if fence_step(line, 0, &mut fence) {
            continue;
        }
        let stripped = line.trim_start_matches(is_python_whitespace);
        let digits = decimal_prefix(stripped);
        if fence.is_some()
            || line.chars().count() < 100
            || !line.ends_with('\n')
            || stripped.starts_with(['#', '>', '|', '{', '['])
            || (digits > 0 && stripped[digits..].starts_with(['.', ')']))
            || line.starts_with("    ")
            || line.starts_with('\t')
        {
            continue;
        }
        if let Some(index) = group_indexes.get(line) {
            groups[*index].1.push(i);
        } else {
            group_indexes.insert(line, groups.len());
            groups.push((line, vec![i]));
        }
    }
    let mut replacement = HashMap::new();
    let mut n = 0;
    for (line, indexes) in groups {
        if indexes.len() < 2 {
            continue;
        }
        let id = n + 1;
        let define = format!("[[TSREF:{id} DEFINE]] {line}");
        let repeat = format!("[[TSREF:{id} REPEAT]]\n");
        if count(&define) + (indexes.len() as u64 - 1) * count(&repeat)
            >= indexes.len() as u64 * count(line)
        {
            continue;
        }
        n = id;
        replacement.insert(indexes[0], define);
        for i in &indexes[1..] {
            replacement.insert(*i, repeat.clone());
        }
    }
    if n == 0 {
        return Ok(ExpansionResult {
            text: source.into(),
            error: None,
        });
    }
    let mut candidate = REPEAT_LEGEND.to_owned();
    for (i, line) in ls.iter().enumerate() {
        candidate.push_str(replacement.get(&i).map(String::as_str).unwrap_or(line));
    }
    let candidate = gated(source, candidate, count);
    if candidate != source {
        let expanded = expand_refs(&candidate, limits, None)?;
        if let Some(error) = expanded.error {
            return Ok(ExpansionResult {
                text: source.into(),
                error: Some(error),
            });
        }
        if expanded.text != source {
            return Err("Repeated-text reconstruction failed".into());
        }
    }
    Ok(ExpansionResult {
        text: candidate,
        error: None,
    })
}
