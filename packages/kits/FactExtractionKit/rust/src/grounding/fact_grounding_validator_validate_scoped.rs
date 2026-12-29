use std::collections::HashSet;

use super::grounding_text::{grounding_tokens, normalize, normalized_aliases, occurrences};
use super::{FactGroundingRejection, FactGroundingReport, FactGroundingValidator, FactSearchProjection};
use crate::contract::{
    FactExtractionRequest, FactExtractionResponse, FactExtractorModelSpec, FactSourceSpan, GroundedFactCandidate,
};

impl FactGroundingValidator {
    pub(crate) fn validate_scoped(response: &FactExtractionResponse, request: &FactExtractionRequest,
        original_source: &str, expected_spec: &FactExtractorModelSpec, chunk: Option<&FactSourceSpan>) -> FactGroundingReport {
        if response.provider_id != expected_spec.provider_id
            || response.model_id != expected_spec.model_id
            || response.model_version != expected_spec.model_version
            || response.schema_version != expected_spec.schema_version
        {
            return FactGroundingReport {
                accepted: vec![],
                rejected: vec![FactGroundingRejection::ResponseIdentityMismatch],
            };
        }
        if response.source_digest != request.source_digest {
            return FactGroundingReport {
                accepted: vec![],
                rejected: vec![FactGroundingRejection::SourceDigestMismatch],
            };
        }
        if response.candidates.len()
            > request
                .maximum_facts
                .min(expected_spec.maximum_facts_per_source)
        {
            return FactGroundingReport {
                accepted: vec![],
                rejected: vec![FactGroundingRejection::TooManyCandidates],
            };
        }

        // Rust `char` and Swift `Unicode.Scalar` are the shared offset unit.
        // UTF-8 byte positions are carried separately on `FactSourceSpan`.
        let source_scalars: Vec<char> = original_source.chars().collect();
        let mut accepted = Vec::new();
        let mut rejected = Vec::new();
        let mut seen = HashSet::new();

        for candidate in &response.candidates {
            let subject = normalize(&candidate.subject);
            let predicate = normalize(&candidate.predicate);
            let object = normalize(&candidate.object);
            let evidence = candidate.evidence_quote.trim().to_string();
            if subject.is_empty()
                || predicate.is_empty()
                || object.is_empty()
                || evidence.is_empty()
            {
                rejected.push(FactGroundingRejection::EmptyField);
                continue;
            }
            if subject.chars().count() > Self::MAXIMUM_FIELD_CHARACTERS
                || predicate.chars().count() > Self::MAXIMUM_FIELD_CHARACTERS
                || object.chars().count() > Self::MAXIMUM_FIELD_CHARACTERS
                || evidence.chars().count() > Self::MAXIMUM_EVIDENCE_CHARACTERS
            {
                rejected.push(FactGroundingRejection::FieldTooLong);
                continue;
            }
            if !candidate.confidence.is_finite() || !(0.0..=1.0).contains(&candidate.confidence) {
                rejected.push(FactGroundingRejection::InvalidConfidence);
                continue;
            }
            let needle: Vec<char> = evidence.chars().collect();
            let occurrences = occurrences(&needle, &source_scalars);
            if occurrences.is_empty() {
                rejected.push(FactGroundingRejection::EvidenceNotFound);
                continue;
            }
            let eligible: Vec<_> = occurrences
                .into_iter()
                .filter(|(start, end)| {
                    request
                        .eligible_source_spans
                        .iter()
                        .any(|span| span.start <= *start && *end <= span.end)
                })
                .collect();
            if eligible.is_empty() {
                rejected.push(FactGroundingRejection::EvidenceOutsideSelectedSpans);
                continue;
            }
            if eligible.len() != 1 {
                rejected.push(FactGroundingRejection::AmbiguousEvidence);
                continue;
            }
            let evidence_tokens = grounding_tokens(&evidence);
            let attributed = candidate.source_attribution_proof.as_ref().map(|proof| match chunk {
                Some(span) => proof.validates_chunk(original_source, &subject, &evidence, &request.source_digest, span),
                None => proof.source_digest == request.source_digest && proof.validates_source(original_source, &subject, &evidence),
            });
            if attributed == Some(false)
                || (!grounding_tokens(&subject).is_subset(&evidence_tokens)
                    && !(attributed == Some(true) && candidate.source_attribution_proof.as_ref().is_some_and(|proof|proof.speaker==subject)))
                || !grounding_tokens(&object).is_subset(&evidence_tokens)
            {
                rejected.push(FactGroundingRejection::UnsupportedValues);
                continue;
            }

            let identity = format!(
                "{}\0{}\0{}",
                subject.to_lowercase(),
                predicate.to_lowercase(),
                object.to_lowercase()
            );
            if !seen.insert(identity) {
                rejected.push(FactGroundingRejection::Duplicate);
                continue;
            }

            let (start, end) = eligible[0];
            let start_utf8_byte = source_scalars[..start].iter().collect::<String>().len();
            let end_utf8_byte = source_scalars[..end].iter().collect::<String>().len();
            let aliases = normalized_aliases(&candidate.search_aliases);
            let projection = FactSearchProjection::build(&subject, &predicate, &object, &aliases);
            accepted.push(GroundedFactCandidate {
                source_attribution_proof: candidate.source_attribution_proof.clone(),
                subject,
                predicate,
                object,
                evidence_quote: evidence,
                evidence_span: FactSourceSpan {
                    start,
                    end,
                    start_utf8_byte,
                    end_utf8_byte,
                },
                confidence: candidate.confidence,
                assertion_kind: candidate.assertion_kind,
                search_aliases: aliases,
                search_projection: projection,
            });
        }
        FactGroundingReport { accepted, rejected }
    }
}
