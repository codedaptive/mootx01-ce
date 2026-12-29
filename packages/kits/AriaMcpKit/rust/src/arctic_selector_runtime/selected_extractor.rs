//! `selected_extractor`: the selected extractor over a selector package.
use super::{
    identity_input, judge_package, judged, selected_recipe, selector_kind, standalone_selector, SelectorKind,
    StandaloneSelector,
};
use fact_extraction_kit::{FactExtractionObserver, FactExtractor, FactExtractorModelSpec};
use fact_extraction_kit_providers::{RuntimeFactExtractor, SelectedTinyFactExtractor};
use model_runtime_kit::RuntimeFailure;
use sha2::{Digest, Sha256};
use std::{path::Path, sync::Arc};

pub(in crate::process_model_runtime) fn selected_extractor(
    runtime: Arc<RuntimeFactExtractor>,
    mut spec: FactExtractorModelSpec,
    directory: &Path,
    threshold_mode: Option<fact_extraction_kit::FactRouterThresholdMode>,
    quality_levels: &std::collections::BTreeMap<String, u8>,
    judge: Option<&Path>,
    owner_id: String,
    observer: Option<Arc<dyn FactExtractionObserver>>,
    jev: Option<fact_extraction_kit_providers::JevJudgeSetup>,
) -> Result<Arc<dyn FactExtractor>, RuntimeFailure> {
    if !directory.is_absolute() {
        return Err(RuntimeFailure::AssetMismatch);
    }
    if selector_kind(directory)? == SelectorKind::Finders {
        let judge = judge_package(directory, judge)?;
        return super::super::fact_finders_runtime::selected_extractor(
            runtime, spec, directory, threshold_mode, quality_levels, judge, owner_id, observer, jev);
    }
    let judge = judge_package(directory, judge)?;
    let StandaloneSelector { selector, library, digest } = standalone_selector(directory, &owner_id)?;
    let identity = format!(
        "arctic-tiny:{:x}",
        Sha256::digest(identity_input(
            format!(
                "{}\n{}\n{}",
                runtime.execution_identity().unwrap_or_default(),
                selector.descriptor.package_id,
                digest
            ),
            judge.as_ref()
        ))
    );
    spec.schema_version = selected_recipe(&digest);
    spec.maximum_input_characters = 1_000_000;
    let selector = Arc::new(selector);
    let extractor = judged(
        SelectedTinyFactExtractor::new(
            spec,
            Some(identity),
            library,
            selector,
            Arc::new(move |prompt, budget| runtime.generate_prompt(prompt, budget)),
        ),
        judge,
        &owner_id,
        jev,
    )?;
    Ok(Arc::new(match observer { Some(observer) => extractor.with_observer(observer), None => extractor }))
}
