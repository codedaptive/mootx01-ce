//! `selected_extractor`: Tiny extraction routed by a finder package, and the
//! leased member classification it routes through.
use super::{load_finder_package, member_descriptors, FINDERS_RECIPE};
use fact_extraction_kit::{
    FactExtractionObserver, FactExtractor, FactExtractorModelSpec, FactFinderMember,
    FactRouterThresholdMode,
};
use fact_extraction_kit_providers::arctic_selector::SPAN_RULE_VERSION;
use fact_extraction_kit_providers::{
    FactFinderSelector, FactJudgePackage, RuntimeFactExtractor, SelectedTinyFactExtractor,
};
use model_runtime_kit::{
    ClassificationRequest, ModelPackageDescriptor, RuntimeClassification, RuntimeFailure, RuntimePriority,
    RuntimeReserveRequest,
};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::Path, sync::Arc};

pub(in crate::process_model_runtime) fn selected_extractor(
    runtime: Arc<RuntimeFactExtractor>,
    mut spec: FactExtractorModelSpec,
    directory: &Path,
    threshold_mode: Option<FactRouterThresholdMode>,
    quality_levels: &BTreeMap<String, u8>,
    judge: Option<FactJudgePackage>,
    owner_id: String,
    observer: Option<Arc<dyn FactExtractionObserver>>,
    jev: Option<fact_extraction_kit_providers::JevJudgeSetup>,
) -> Result<Arc<dyn FactExtractor>, RuntimeFailure> {
    let package = load_finder_package(directory, threshold_mode)
        .and_then(|package| package.with_quality_levels(quality_levels))
        .map_err(|reason| super::super::arctic_selector_runtime::refused("finder package", &reason))?;
    // The quality level report, once per build.
    eprintln!("mootx01: fact quality levels: {}", package.quality_level_report());
    let descriptors = member_descriptors(&package)?;
    let digest = package.template_sha256.clone();
    // The identity covers the Tiny runtime, the manifest (which pins the router
    // config), the split vocabulary, every member's descriptor and the library,
    // so a change to any of them re-extracts. A threshold mode the setting
    // makes differ from the package's own is appended, so switching it
    // re-extracts; a setting that changes nothing leaves the text unchanged.
    // Likewise the quality levels: the kinds whose applied rule differs from
    // the rule the default level applies are appended, so an estate at the
    // default levels (or at levels whose rules equal the default's) never
    // re-extracts.
    let members: Vec<&str> = descriptors.iter().map(|(_, d)| d.package_id.as_str()).collect();
    let mut base = format!(
        "{}\n{}\n{}\n{}\n{}",
        runtime.execution_identity().unwrap_or_default(),
        package.manifest_sha256,
        package.vocab_sha256,
        members.join("\n"),
        digest
    );
    if package.router.mode != package.router.package_mode {
        base.push_str(&format!("\nthreshold_mode:{}", package.router.mode.name()));
    }
    let levels = package.quality_level_identity();
    if !levels.is_empty() {
        base.push_str(&format!("\nquality_levels:{levels}"));
    }
    let identity = format!(
        "finders-tiny:{:x}",
        Sha256::digest(super::super::arctic_selector_runtime::identity_input(base, judge.as_ref()))
    );
    let library = package.library.clone();
    let classify_owner = owner_id.clone();
    let descriptors: BTreeMap<String, ModelPackageDescriptor> = descriptors.into_iter().collect();
    let selector = FactFinderSelector::new(
        package,
        Arc::new(move |member: &str, _kind: FactFinderMember, request: &ClassificationRequest| {
            let descriptor = descriptors.get(member).ok_or(RuntimeFailure::UnsupportedPackage)?;
            classify(descriptor, &classify_owner, request)
        }),
    )
    .map_err(|reason| super::super::arctic_selector_runtime::refused("finder package", &reason))?;
    // The recipe names the finders recipe version, the span rule the finders split
    // with and the library digest, so changing any of them re-extracts.
    spec.schema_version = format!("{FINDERS_RECIPE}:{SPAN_RULE_VERSION}:{digest}");
    spec.maximum_input_characters = 1_000_000;
    let extractor = super::super::arctic_selector_runtime::judged(
        SelectedTinyFactExtractor::new(
            spec,
            Some(identity),
            library,
            Arc::new(selector),
            Arc::new(move |prompt, budget| runtime.generate_prompt(prompt, budget)),
        ),
        judge,
        &owner_id,
        jev,
    )?;
    Ok(Arc::new(match observer { Some(observer) => extractor.with_observer(observer), None => extractor }))
}

/// One leased classification in the shared manager.
fn classify(
    descriptor: &ModelPackageDescriptor,
    owner_id: &str,
    request: &ClassificationRequest,
) -> Result<RuntimeClassification, RuntimeFailure> {
    let runtime = super::super::manager();
    runtime.register(descriptor.clone())?;
    let lease = runtime.reserve(RuntimeReserveRequest {
        owner_id: owner_id.into(),
        package_id: descriptor.package_id.clone(),
        priority: RuntimePriority::Background,
        request_bytes: 0,
        deadline_millis: request.deadline_millis,
    })?;
    let result = runtime
        .session(&descriptor.package_id, &lease)
        .and_then(|session| runtime.classify(&session, request));
    runtime.release(&lease);
    result
}
