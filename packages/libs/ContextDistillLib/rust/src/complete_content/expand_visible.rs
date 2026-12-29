//! Expansion of a visible-reference rendering back to source text.

use std::collections::HashMap;
use super::expansion_result::ExpansionResult;
use super::repeat_legend::REPEAT_LEGEND;
use super::visible_notice::VISIBLE_NOTICE;
use super::reference_expansion_limits::ReferenceExpansionLimits;
use super::expand_refs::expand_refs;
use super::lines::lines;
use super::ref_tags::{linked_id, ref_tag};

pub(super) fn expand_visible(source: &str, limits: ReferenceExpansionLimits) -> Result<ExpansionResult, String> {
    let Some(body) = source.strip_prefix(&format!("{VISIBLE_NOTICE}{REPEAT_LEGEND}")) else {
        return Ok(ExpansionResult {
            text: source.into(),
            error: None,
        });
    };
    let mut defs = HashMap::new();
    let mut output = REPEAT_LEGEND.to_owned();
    for line in lines(body) {
        if let Some((id, value)) = ref_tag(line, " DEFINE]] ") {
            if let Some(link) = linked_id(value) {
                defs.insert(id, link);
            }
        }
        if let Some(rest) = line.strip_prefix("entry ") {
            if let Some((link, reference)) = rest.split_once(": ") {
                if !link.is_empty() && link.bytes().all(|c| c.is_ascii_digit()) {
                    if let Some((id, "\n")) = ref_tag(reference, " REPEAT]]") {
                        if defs.get(id).copied() != Some(link) {
                            return Err("Visible identity mismatch".into());
                        }
                        output.push_str(reference);
                        continue;
                    }
                }
            }
        }
        output.push_str(line);
    }
    let expanded = expand_refs(&output, limits, Some(source.len()))?;
    if expanded.error.is_some() {
        Ok(ExpansionResult {
            text: source.into(),
            error: expanded.error,
        })
    } else {
        Ok(expanded)
    }
}
