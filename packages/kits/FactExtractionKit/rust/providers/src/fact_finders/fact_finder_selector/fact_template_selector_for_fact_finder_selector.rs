//! `FactFinderSelector` as a `FactTemplateSelector`: split, one pass per seed member, and the route.
use super::FactFinderSelector;
use crate::arctic_selector::split_source;
use crate::gliclass_member::rewrite_source;
use fact_extraction_kit::{
    record_bytes, route_record, FactExtractionError, FactRouteExplanation, FactRouteGroupDetail, FactRoutedFinding, FactSelectorPass,
    FactTemplateFinding, FactTemplateSelector, FactTemplateSourceSpan,
};
use std::collections::BTreeMap;

fn pass_mismatch() -> FactExtractionError {
    FactExtractionError::InvalidRequest("selector pass contract mismatch".into())
}

impl FactTemplateSelector for FactFinderSelector {
    fn span_budget(&self) -> usize {
        self.package.span_budget
    }
    fn split(
        &self,
        text: &str,
        maximum_content_tokens: usize,
    ) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        split_source(&self.split_tokenizer, text, maximum_content_tokens).map_err(FactExtractionError::InvalidRequest)
    }

    /// One pass per seed member (`FactFinderPackage::members`).
    fn find_passes(&self) -> usize {
        self.members.len()
    }

    /// Seed member `pass` over every span: its calibrated probability per
    /// template of its finder.
    fn find_pass(&self, pass: usize, spans: &[String]) -> Result<FactSelectorPass, FactExtractionError> {
        let member = self.member(pass).ok_or_else(pass_mismatch)?;
        let mut values = Vec::with_capacity(spans.len());
        for span in spans {
            values.push(match &member.seed.arctic {
                Some(arctic) => self.probabilities(&member.seed.name, member.variant.kind, span.clone(),
                    arctic.routing_labels(), arctic.labels())?,
                None => self.probabilities(&member.seed.name, member.variant.kind, rewrite_source(span),
                    member.finder.gliclass_labels(), &member.finder.labels)?,
            });
        }
        Ok(FactSelectorPass::Probabilities(values))
    }

    /// The record's entries from every member's pass (the type's summary):
    /// `route_explained`'s entries.
    fn route(&self, spans: &[String], passes: &[FactSelectorPass]) -> Result<Vec<FactRoutedFinding>, FactExtractionError> {
        Ok(self.route_explained(spans, passes)?.entries)
    }

    /// The route with each finder's variant probabilities and router output,
    /// in finder order. Swift: `RuntimeFactFinders.routeExplained`.
    fn route_explained(&self, spans: &[String], passes: &[FactSelectorPass]) -> Result<FactRouteExplanation, FactExtractionError> {
        if passes.len() != self.members.len() {
            return Err(pass_mismatch());
        }
        let mut by_seed: BTreeMap<&str, &Vec<BTreeMap<String, f64>>> = BTreeMap::new();
        for (member, pass) in (0..passes.len()).filter_map(|p| self.member(p)).zip(passes) {
            match pass {
                FactSelectorPass::Probabilities(values) if values.len() == spans.len() => {
                    by_seed.insert(member.seed.name.as_str(), values);
                }
                _ => return Err(pass_mismatch()),
            }
        }
        let mut routed = Vec::new();
        let mut groups = Vec::new();
        for finder in &self.package.finders {
            let mut variants = BTreeMap::new();
            for variant in &finder.variants {
                // The seed mean, summed in seed order as the lab sums it (p2_router `variant_probs`).
                let means = (0..spans.len())
                    .map(|index| {
                        finder
                            .labels
                            .iter()
                            .map(|template| {
                                let mut sum = 0.0;
                                for seed in &variant.seeds {
                                    sum += by_seed[seed.name.as_str()][index][template];
                                }
                                (template.clone(), sum / variant.seeds.len() as f64)
                            })
                            .collect()
                    })
                    .collect();
                variants.insert(variant.id.clone(), means);
            }
            let record = record_bytes(&variants, &finder.router);
            let output = route_record(&record.bytes, &record.trusted_spans, &finder.router, self.package.router.mode,
                self.package.router.ceiling);
            for sent in output.send.iter().cloned() {
                routed.push(FactRoutedFinding {
                    span: sent.trusted_span.ok_or_else(pass_mismatch)?,
                    finding: FactTemplateFinding {
                        confidence: record.trusted_probabilities[&sent.template],
                        template: sent.template,
                        variant: None,
                    },
                });
            }
            groups.push(FactRouteGroupDetail { finder: finder.name.clone(), variant_probabilities: variants, output });
        }
        Ok(FactRouteExplanation { entries: routed, groups })
    }
}
