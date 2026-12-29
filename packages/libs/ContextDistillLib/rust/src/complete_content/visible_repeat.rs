//! The visible-reference rendering of repeated lines.

use std::collections::HashMap;
use super::counter::Counter;
use super::expansion_result::ExpansionResult;
use super::repeat_legend::REPEAT_LEGEND;
use super::reference_expansion_limits::ReferenceExpansionLimits;
use super::visible_notice::VISIBLE_NOTICE;
use super::gated::gated;
use super::lines::lines;
use super::ref_tags::{linked_id, ref_tag};
use super::repeat::repeat;

pub(super) fn visible_repeat(
    source: &str,
    count: &Counter<'_>,
    limits: ReferenceExpansionLimits,
) -> Result<ExpansionResult, String> {
    if source.contains(VISIBLE_NOTICE) {
        return Ok(ExpansionResult {
            text: source.into(),
            error: None,
        });
    }
    let prior = repeat(source, count, limits)?;
    if prior.error.is_some() {
        return Ok(prior);
    }
    if prior.text == source {
        return Ok(ExpansionResult {
            text: source.into(),
            error: None,
        });
    }
    let mut defs = HashMap::new();
    let mut out = format!("{VISIBLE_NOTICE}{REPEAT_LEGEND}");
    let mut cues = 0;
    for line in lines(
        prior
            .text
            .strip_prefix(REPEAT_LEGEND)
            .ok_or("Missing repeat legend")?,
    ) {
        if let Some((id, value)) = ref_tag(line, " DEFINE]] ") {
            if let Some(link) = linked_id(value) {
                defs.insert(id, link);
            }
        }
        if let Some((id, "\n")) = ref_tag(line, " REPEAT]]") {
            if let Some(link) = defs.get(id) {
                out.push_str(&format!("entry {link}: "));
                cues += 1;
            }
        }
        out.push_str(line);
    }
    if cues == 0 {
        return Ok(ExpansionResult {
            text: source.into(),
            error: None,
        });
    }
    Ok(ExpansionResult {
        text: gated(source, out, count),
        error: None,
    })
}
