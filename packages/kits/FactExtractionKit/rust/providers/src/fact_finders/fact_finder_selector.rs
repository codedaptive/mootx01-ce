//! `FactFinderSelector`: the finder router as the product's `FactTemplateSelector`.
use super::{FactFinderMemberRef, FactFinderPackage, FinderClassify, FACT_FINDERS_ARCHITECTURE};
use crate::arctic_selector::wordpiece_split_tokenizer;
use fact_extraction_kit::{FactExtractionError, FactFinderMember};
use model_runtime_kit::{ClassificationRequest, RuntimeFailure, RuntimeLabel};
use std::{collections::BTreeMap, sync::Arc};
use tokenizers::Tokenizer;

mod fact_template_selector_for_fact_finder_selector;

/// The finder router as the product's `FactTemplateSelector`. Splitting is the
/// Arctic span split over the package's `vocab.txt`. Each seed member is one
/// pass: it scores every span of the record (GLiClass with one prompt over the
/// finder's label texts in canonical order, the span `<<`-rewritten; Arctic
/// over its categories head), returning calibrated probabilities. The route
/// takes, per finder, each variant's seed mean per span, the record's score
/// bytes (`record_bytes`) and the router's send list (`route_record`, the
/// package's threshold mode and ceiling); each sent template is one entry on
/// the trusted variant's best span, its confidence that span's trusted
/// probability. The fact finder's entries come first, then the factoid
/// finder's. Swift: `RuntimeFactFinders`.
pub struct FactFinderSelector {
    package: FactFinderPackage,
    /// `FactFinderPackage::members` as (finder, variant, seed) indices, built once.
    members: Vec<(usize, usize, usize)>,
    split_tokenizer: Tokenizer,
    classify: Arc<FinderClassify>,
}

impl FactFinderSelector {
    /// Finders over `package` whose classifications go through `classify`.
    pub fn new(package: FactFinderPackage, classify: Arc<FinderClassify>) -> Result<Self, String> {
        let split_tokenizer = wordpiece_split_tokenizer(&package.directory.join("vocab.txt"))?;
        let members = package
            .finders
            .iter()
            .enumerate()
            .flat_map(|(f, finder)| {
                finder.variants.iter().enumerate().flat_map(move |(v, variant)| (0..variant.seeds.len()).map(move |s| (f, v, s)))
            })
            .collect();
        Ok(Self { package, members, split_tokenizer, classify })
    }

    /// Seed member `pass` (pass order).
    fn member(&self, pass: usize) -> Option<FactFinderMemberRef<'_>> {
        let &(f, v, s) = self.members.get(pass)?;
        let finder = &self.package.finders[f];
        let variant = &finder.variants[v];
        Some(FactFinderMemberRef { finder, variant, seed: &variant.seeds[s] })
    }

    fn probabilities(
        &self,
        member: &str,
        kind: FactFinderMember,
        text: String,
        labels: Vec<RuntimeLabel>,
        templates: &[String],
    ) -> Result<BTreeMap<String, f64>, FactExtractionError> {
        let request = ClassificationRequest {
            request_id: uuid::Uuid::new_v4(),
            text,
            limit: labels.len(),
            labels,
            multi_label: true,
            task_recipe: FACT_FINDERS_ARCHITECTURE.into(),
            deadline_millis: model_runtime_kit::now_millis().saturating_add(60_000),
        };
        let response = (self.classify)(member, kind, &request).map_err(|error| match error {
            RuntimeFailure::ReservedMarker => {
                FactExtractionError::InvalidRequest("selector span holds a reserved GLiClass marker".into())
            }
            RuntimeFailure::RequestLimitExceeded => {
                FactExtractionError::NeedsSubdivision("finder member input exceeds its largest sequence length".into())
            }
            other => FactExtractionError::Unavailable(format!("finder member: {}", model_runtime_kit::protocol::runtime_failure_name(&other))),
        })?;
        if response.truncated
            || response.covered_labels != request.labels.len()
            || response.request_id != request.request_id
            || !response.scores.iter().map(|s| &s.label_id).eq(request.labels.iter().map(|l| &l.id))
        {
            return Err(FactExtractionError::InferenceFailed("incomplete finder output".into()));
        }
        let mut values = BTreeMap::new();
        for (score, template) in response.scores.iter().zip(templates) {
            if !score.value.is_finite() || !(0.0..=1.0).contains(&score.value) {
                return Err(FactExtractionError::InferenceFailed("invalid finder probability".into()));
            }
            values.insert(template.clone(), score.value);
        }
        Ok(values)
    }
}
