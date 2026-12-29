//! `configured_extraction_cycle`, the signal-14 cycle build every `build_*_cycle` entry
//! shares. Over the 150-line limit: its body is one ordered sequence of gates (mootai child,
//! preferences, provider, preferred worker, config, stage switches, levels, model assets)
//! that cannot be split without a logic edit.

use std::sync::Arc;

use crate::server::redact_estate_secret;

use super::{
    extraction_cycle, fact_chain_settings, CycleClock, jev_judge_setup, nuextract_model_directory, read_fact_config,
    read_fact_extraction_preferences, try_configure_mootai_child, FactChainPreferences, FactChainSettings,
    TypedFactExtractionCycle,
};

pub(super) fn configured_extraction_cycle(
    coord: &Arc<std::sync::Mutex<genius_locus_kit::EstateCoordinator>>,
    handle: genius_locus_kit::EstateHandle,
    config_dir: Option<&std::path::Path>,
    secret: Option<&str>,
    settle: bool,
    observer: Option<Arc<dyn fact_extraction_kit::FactExtractionObserver>>,
) -> Option<TypedFactExtractionCycle> {
    let mootai = try_configure_mootai_child(config_dir);
    let (notices, extractor_setting) =
        read_fact_extraction_preferences::read_fact_extraction_preferences(coord, &handle, secret)?;
    macro_rules! notice {
        ($($arg:tt)*) => { if notices { eprintln!($($arg)*); } };
    }
    if extractor_setting == genius_locus_kit::EstatePreferenceValue::Apple {
        notice!(
            "AriaResident: fact_extractor=apple is unavailable on the Rust product; no extractor is available, so signal 14 is inactive"
        );
        return None;
    }

    // Resolve the configuration directory and load any path overrides from
    // config.json. Keys this port does not read are ignored by the parser.
    let owned_dir;
    let dir: &std::path::Path = match config_dir {
        Some(p) => p,
        None => {
            owned_dir = moot_product_identity::storage::configuration_directory();
            &owned_dir
        }
    };
    if let Ok(mut coordinator)=coord.lock() {
        if let Err(error)=crate::preferred_worker_builder::configure(&mut coordinator,&handle,dir) {
            eprintln!("mootx01: preferred worker configuration rejected: {}", redact_estate_secret(&error, secret));
            coordinator.clear_preferred_worker_configuration(&handle);
            notice!("AriaResident: the preferred worker configuration was rejected; no extractor is available, so signal 14 is inactive");
            return None;
        }
    }
    // The Tiny loads only through the mootai child, so with no child this build
    // returns None rather than a cycle whose first load would fail. This gate covers
    // signal 14 only. Other packages on other paths still reach route_load, which
    // with no child installed fails a package a kit's registration matches
    // (UnavailableBackend) and sends any other to the in-process factory, which
    // refuses what it does not serve (UnsupportedPackage). The notice prints
    // at each build with the master On: at each resident build (start, turn-on,
    // signal 14 re-registration), dream run or drain.
    if let Err(reason) = mootai {
        notice!("AriaResident: mootai unavailable ({reason}), the Tiny cannot load; no extractor is available, so signal 14 is inactive");
        return None;
    }
    // An unreadable, malformed or key-repeating explicit configuration must not
    // silently activate the unselected legacy extractor.
    let extraction_config = match read_fact_config(dir) {
        Ok(config) => config,
        Err(error) => {notice!("AriaResident: {error}; no extractor is available, so signal 14 is inactive"); return None;}
    };
    if let Some(provider) = extraction_config.as_ref()
        .and_then(|root| root.get("fact_extraction")?.get("provider")) {
        if !matches!(provider.as_str(), Some("nuextract" | "tiny")) {
            notice!("AriaResident: unsupported fact extraction provider; no extractor is available, so signal 14 is inactive");
            return None;
        }
    }
    let chain_preferences = match coord.lock().ok().and_then(|guard| guard.preference_table(&handle).ok())
        .map(|table| FactChainPreferences::read(&table)) {
        Some(Ok(preferences)) => preferences,
        Some(Err(error)) => {
            notice!("AriaResident: {}; no extractor is available, so signal 14 is inactive", redact_estate_secret(&error, secret));
            return None;
        }
        None => {notice!("AriaResident: the estate preferences are unavailable; no extractor is available, so signal 14 is inactive"); return None;}
    };
    let FactChainSettings { selector_package, judge_package, threshold_mode, extractor_unit, .. } =
        match fact_chain_settings(extraction_config.as_ref(), &chain_preferences) {
            Ok(settings) => settings,
            Err(error) => {notice!("AriaResident: {error}; no extractor is available, so signal 14 is inactive"); return None;}
        };
    // The Tiny's preferred unit for this process, read at its next load (`process_model_runtime::tiny_unit`).
    // This port has no Neural Engine backend: an engine preference starts at the GPU, and the Tiny's
    // placement line says so when it loads.
    crate::process_model_runtime::set_tiny_unit(extractor_unit);
    // The per-kind quality levels, read after the stage switches.
    let quality_levels = match chain_preferences.quality_levels() {
        Ok(levels) => levels,
        Err(error) => {notice!("AriaResident: {error}; no extractor is available, so signal 14 is inactive"); return None;}
    };
    let settings = moot_product_identity::settings::load(dir);
    let current_executable = std::env::current_exe().ok();
    let onnx_asset = settings
        .fact_extraction_onnx_asset
        .map(std::path::PathBuf::from)
        .or_else(|| nuextract_model_directory(dir, current_executable.as_deref()));
    let tokenizer = settings
        .fact_extraction_tokenizer
        .map(std::path::PathBuf::from)
        .or_else(|| onnx_asset.as_ref().map(|d| d.join("tokenizer.json")));
    let model_version = settings
        .fact_extraction_model_version
        .unwrap_or_else(|| crate::process_model_runtime::DEFAULT_MODEL_VERSION.into());
    if let Some(package) = settings.fact_extraction_native_package {
        let client = match crate::process_model_runtime::native_package_extractor_selected(
            std::path::Path::new(&package),
            uuid::Uuid::from_bytes(handle.estate_uuid).to_string(),selector_package.as_deref(),threshold_mode,
            &quality_levels,judge_package.as_deref(),observer,jev_judge_setup(&chain_preferences,
            coord.lock().ok().and_then(|guard| guard.preference_table(&handle).ok()))) {
            Ok(client) => client,
            Err(error) => {
                notice!("AriaResident: native fact package unavailable ({error}); no extractor is available, so signal 14 is inactive");
                return None;
            }
        };
        return extraction_cycle(client, coord, handle, settle, CycleClock::wall());
    }
    let (onnx_asset, tokenizer) = match (onnx_asset, tokenizer) {
        (Some(onnx_asset), Some(tokenizer)) => (onnx_asset, tokenizer),
        _ => {
            notice!(
                "AriaResident: NuExtract is selected but no configured or bundled model is available; no extractor is available, so signal 14 is inactive"
            );
            return None;
        }
    };

    let client: Arc<dyn fact_extraction_kit::contract::FactExtractor> =
        match crate::process_model_runtime::tiny_extractor_selected(
            &onnx_asset,&tokenizer,&model_version,
            uuid::Uuid::from_bytes(handle.estate_uuid).to_string(),selector_package.as_deref(),threshold_mode,
            &quality_levels,judge_package.as_deref(),observer,jev_judge_setup(&chain_preferences,
            coord.lock().ok().and_then(|guard| guard.preference_table(&handle).ok()))) {
            Ok(c) => c,
            Err(e) => {
                notice!("AriaResident: NuExtract package unavailable ({e}); no extractor is available, so signal 14 is inactive");
                return None;
            }
        };

    // Delegate activation and cycle construction to the testable seam.
    // The returned closure re-reads the authoritative estate setting before
    // each activation and extraction batch.
    extraction_cycle(client, coord, handle, settle, CycleClock::wall())
}
