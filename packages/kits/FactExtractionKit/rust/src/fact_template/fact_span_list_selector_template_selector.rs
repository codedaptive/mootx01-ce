use super::{FactRoutedFinding, FactSelectorPass, FactSpanListSelector, FactTemplateSelector, FactTemplateSourceSpan};
use crate::FactExtractionError;

impl<T: FactSpanListSelector> FactTemplateSelector for T {
    fn split(
        &self,
        text: &str,
        maximum_content_tokens: usize,
    ) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        FactSpanListSelector::split(self, text, maximum_content_tokens)
    }
    fn find_passes(&self) -> usize {
        1
    }
    fn find_pass(&self, _pass: usize, spans: &[String]) -> Result<FactSelectorPass, FactExtractionError> {
        Ok(FactSelectorPass::Lists(
            spans.iter().map(|span| FactSpanListSelector::find(self, span)).collect::<Result<_, _>>()?,
        ))
    }
    fn route(&self, spans: &[String], passes: &[FactSelectorPass]) -> Result<Vec<FactRoutedFinding>, FactExtractionError> {
        match passes {
            [FactSelectorPass::Lists(lists)] if lists.len() == spans.len() => Ok(lists
                .iter()
                .enumerate()
                .flat_map(|(span, list)| list.iter().map(move |finding| FactRoutedFinding { span, finding: finding.clone() }))
                .collect()),
            _ => Err(FactExtractionError::InvalidRequest("selector pass contract mismatch".into())),
        }
    }
}
