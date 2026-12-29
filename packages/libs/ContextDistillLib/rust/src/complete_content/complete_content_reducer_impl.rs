//! `CompleteContentReducer::distill`: the complete-form transform pipeline.

use crate::digest::source_digest;
use super::json;
use super::complete_content_reducer::CompleteContentReducer;
use super::complete_content_result::CompleteContentResult;
use super::repeat_legend::REPEAT_LEGEND;
use super::visible_notice::VISIBLE_NOTICE;
use super::reference_expansion_limits::ReferenceExpansionLimits;
use super::time_intro::TIME_INTRO;
use super::version::VERSION;
use super::clocks::clocks;
use super::expand_refs::expand_refs;
use super::expand_visible::expand_visible;
use super::lines::lines;
use super::repeat::repeat;
use super::timestamps::timestamps;
use super::visible_repeat::visible_repeat;

impl CompleteContentReducer {
    /// Distils source using the supplied expansion bounds and token counter.
    /// Returns an error for malformed reserved reference syntax.
    pub fn distill(
        source: &str,
        limits: ReferenceExpansionLimits,
        count: impl Fn(&str) -> u64,
    ) -> Result<CompleteContentResult, String> {
        let mut visible = false;
        let mut text = source.to_owned();
        let mut expansion_error = None;
        if source.starts_with(&format!("{VISIBLE_NOTICE}{REPEAT_LEGEND}")) {
            let expanded = expand_visible(source, limits)?;
            expansion_error = expanded.error;
            visible = expansion_error.is_none();
        } else if !source.starts_with(TIME_INTRO) {
            text = clocks(&text, &count);
            text = json::tables(&text, &count);
            if !lines(source).iter().any(|l| *l == json::TABLE_LEGEND) {
                let referenced = repeat(&text, &count, limits)?;
                text = referenced.text;
                expansion_error = referenced.error;
            }
            text = json::blocks(&text, &count);
            text = json::declarations(&text, &count);
            text = timestamps(&text, &count);
            if text.starts_with(REPEAT_LEGEND) {
                let expanded = expand_refs(&text, limits, None)?;
                if expanded.error.is_some() {
                    text = source.to_owned();
                    expansion_error = expanded.error;
                } else {
                    let intermediate = expanded.text;
                    let rendered = visible_repeat(&intermediate, &count, limits)?;
                    if rendered.error.is_some() {
                        text = source.to_owned();
                        expansion_error = rendered.error;
                    } else if rendered.text != intermediate && count(&rendered.text) < count(source)
                    {
                        if expand_visible(&rendered.text, limits)?.text != intermediate {
                            return Err("Visible-reference reconstruction failed".into());
                        }
                        text = rendered.text;
                        visible = true;
                    }
                }
            }
        }
        Ok(CompleteContentResult {
            version: VERSION.into(),
            source_sha256: source_digest(source),
            representation_sha256: source_digest(&text),
            original_tokens: count(source),
            output_tokens: count(&text),
            text,
            visible_refs: visible,
            quality_qualified: false,
            model_assistance: false,
            reference_expansion_error: expansion_error,
        })
    }
}
