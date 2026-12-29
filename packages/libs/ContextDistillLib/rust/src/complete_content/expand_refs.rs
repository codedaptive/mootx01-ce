//! Expansion of `[[TSREF:n ...]]` references back to source text.

use std::collections::HashMap;
use super::expansion_result::ExpansionResult;
use super::repeat_legend::REPEAT_LEGEND;
use super::reference_expansion_error::ReferenceExpansionError;
use super::reference_expansion_limits::ReferenceExpansionLimits;
use super::lines::lines;
use super::ref_tags::ref_tag;

pub(super) fn expand_refs(
    text: &str,
    limits: ReferenceExpansionLimits,
    ratio_base_bytes: Option<usize>,
) -> Result<ExpansionResult, String> {
    let Some(body) = text.strip_prefix(REPEAT_LEGEND) else {
        return Ok(ExpansionResult {
            text: text.into(),
            error: None,
        });
    };
    let mut defs = HashMap::new();
    let mut out = String::new();
    let ratio_limit = ratio_base_bytes
        .unwrap_or(text.len())
        .checked_mul(limits.max_ratio);
    for line in lines(body) {
        let value;
        if let Some((id, defined)) = ref_tag(line, " DEFINE]] ") {
            if defs.insert(id, defined).is_some() {
                return Err("Duplicate definition".into());
            }
            value = defined;
        } else if let Some((id, "\n")) = ref_tag(line, " REPEAT]]") {
            value = defs
                .get(id)
                .copied()
                .ok_or("Forward or unknown reference")?;
        } else {
            value = line;
        }
        let attempted = out.len().checked_add(value.len());
        let exceeds = match attempted {
            None => true,
            Some(n) => n > limits.max_bytes || ratio_limit.map_or(false, |limit| n > limit),
        };
        if exceeds {
            return Ok(ExpansionResult {
                text: text.into(),
                error: Some(ReferenceExpansionError {
                    code: "reference_expansion_limit_exceeded".into(),
                    message: "Reference expansion limit exceeded".into(),
                    attempted_bytes: attempted.unwrap_or(usize::MAX),
                    max_bytes: limits.max_bytes,
                    max_ratio: limits.max_ratio,
                }),
            });
        }
        out.push_str(value);
    }
    Ok(ExpansionResult {
        text: out,
        error: None,
    })
}
