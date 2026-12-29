use fact_extraction_kit::*;
use std::collections::{BTreeMap, BTreeSet};

use super::grounding_text::GroundingText;
use super::SelectedTinyFactExtractor;

impl SelectedTinyFactExtractor {
    /// The fixed no-model check on one entry's output (contract 2.0.0 C5 v2).
    /// The output must be JSON (`incomplete_output`) holding exactly the
    /// template's key with a list value (`wrong_key`); `[]` holds nothing.
    /// Each row is refused with one named reason, checked in this order:
    /// - `wrong_fields`: not an object of exactly the prompt's aliases with string values;
    /// - a row whose every asked value is empty or only Unicode White_Space is "nothing here": no fact and no refusal;
    /// - the template's fixed fields are then set;
    /// - `ungrounded`: a non-empty, non-fixed value that is not in the span as whole words (`GroundingText`),
    ///   a glue char beside the match, or at the value's own first or last char, counting as no boundary
    ///   (so a control at a value's edge is `ungrounded`, not `control_in_evidence`);
    /// - `missing_required`: a required field, or every field of a required-any-of group, is blank;
    /// - `invalid_birthday_precision`, `field_too_long`, `evidence_too_wide`;
    /// - `control_in_evidence`: the evidence interval holds a control or bidi control (`GroundingText::is_control`);
    /// - `invalid_projection`.
    ///
    /// Reasons are prefixed with the selection key. Swift: `parse`.
    pub(super) fn parse(
        &self,
        raw: &str,
        selection: &FactTemplateSelection,
        text: &str,
        date: Option<&str>,
        speaker: Option<&str>,
        row_id: &str,
    ) -> Result<(Vec<ShapedFactCandidate>, Vec<String>), FactExtractionError> {
        let key = selection.key();
        let Ok(decoded) = serde_json::from_str::<serde_json::Value>(raw) else {
            return Ok((vec![], vec![format!("{key}:incomplete_output")]));
        };
        let layout = self.library.layout(selection)?;
        let rows = match decoded.as_object() {
            Some(root) if root.len() == 1 => root.get(&layout.model_key(selection)).and_then(|v| v.as_array()),
            _ => None,
        };
        let Some(rows) = rows else {
            return Ok((vec![], vec![format!("{key}:wrong_key")]));
        };
        // The model is asked for every field except the template's fixed ones.
        let fixed = &self.library.templates[&selection.template].fixed;
        let asked: Vec<&String> = layout.fields.iter().filter(|f| !fixed.contains_key(*f)).collect();
        let aliases: BTreeSet<String> = asked.iter().map(|f| layout.model_field(f).to_owned()).collect();
        let grounding = GroundingText::new(text);
        let mut out = Vec::new();
        let mut rejected = Vec::new();
        for row in rows {
            let Ok(model_fields) = serde_json::from_value::<BTreeMap<String, String>>(row.clone()) else {
                rejected.push(format!("{key}:wrong_fields"));
                continue;
            };
            if model_fields.keys().cloned().collect::<BTreeSet<_>>() != aliases {
                rejected.push(format!("{key}:wrong_fields"));
                continue;
            }
            let mut fields: BTreeMap<String, String> = asked
                .iter()
                .map(|f| ((*f).clone(), model_fields[layout.model_field(f)].clone()))
                .collect();
            // A row whose every asked value is blank (empty, or only Unicode White_Space, the set
            // `GroundingText` collapses) is "nothing here". A row with any non-blank value is grounded as is.
            if fields.values().all(|v| v.chars().all(char::is_whitespace)) {
                continue;
            }
            // Fixed words are set once a row has content, so the required-field and projection checks see
            // them; grounding and evidence skip them, as the word need not appear in the text.
            fields.extend(fixed.iter().map(|(k, v)| (k.clone(), v.clone())));
            let extracted: Vec<&String> = fields
                .iter()
                .filter(|(k, v)| !fixed.contains_key(*k) && !v.is_empty())
                .map(|(_, v)| v)
                .collect();
            if !extracted.iter().all(|v| grounding.whole_word_range(v).is_some()) {
                rejected.push(format!("{key}:ungrounded"));
                continue;
            }
            let filled = |field: &String| fields.get(field).is_some_and(|v| !v.trim().is_empty());
            if !layout.required_fields.iter().all(filled)
                || !layout.required_any_of.iter().all(|g| g.iter().any(filled))
            {
                rejected.push(format!("{key}:missing_required"));
                continue;
            }
            let evidence = grounding.evidence(&extracted);
            let payload = FactTemplatePayload {
                template: selection.template.clone(),
                variant: selection.variant.clone(),
                parent: self.library.templates[&selection.template].parent.clone(),
                fields,
                conversation_date: date.map(str::to_owned),
                speaker: speaker.map(str::to_owned),
                source_row_id: row_id.into(),
                library_digest: self.library.digest.clone(),
                bit: Some(self.library.templates[&selection.template].bit),
                // Set when the candidate is scored (`scored`), once it is known to be stored.
                confidence: None,
                finder_confidence: None,
            };
            if !valid_template_variant(&payload) {
                rejected.push(format!("{key}:invalid_birthday_precision"));
                continue;
            }
            let (subject, predicate, object) = template_projection(&payload, &self.library);
            if subject.chars().count() > FactGroundingValidator::MAXIMUM_FIELD_CHARACTERS
                || object.chars().count() > FactGroundingValidator::MAXIMUM_FIELD_CHARACTERS
            {
                rejected.push(format!("{key}:field_too_long"));
                continue;
            }
            let Some(evidence) = evidence else {
                rejected.push(format!("{key}:evidence_too_wide"));
                continue;
            };
            if evidence.chars().any(GroundingText::is_control) {
                rejected.push(format!("{key}:control_in_evidence"));
                continue;
            }
            let candidate = FactCandidate {
                subject,
                predicate,
                object,
                evidence_quote: evidence,
                // The parser's fixed confidence; the judge, when configured, replaces it (`scored`).
                confidence: 0.5,
                assertion_kind: FactAssertionKind::Asserted,
                search_aliases: vec![],
                source_attribution_proof: None,
            };
            let Some(value) = template_canonical(payload, &self.library)
                .filter(|value| validate_template_candidate(&candidate, value, text, &self.library))
            else {
                rejected.push(format!("{key}:invalid_projection"));
                continue;
            };
            out.push(ShapedFactCandidate {
                candidate,
                canonical_value: value,
                judge_source: FactJudgeSource::Local,
            });
        }
        Ok((out, rejected))
    }
}
