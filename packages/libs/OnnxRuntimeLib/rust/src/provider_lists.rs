use std::collections::BTreeMap;
use std::path::Path;

use crate::build_platform::build_platform;
use crate::describe_provider_lists::describe_provider_lists;
use crate::initialize::initialize;
use crate::library_carries::library_carries;
use crate::provider_platform::ProviderPlatform;
use crate::resolve_entry::resolve_entry;
use crate::resolved_lists::resolved_lists;
use crate::rung_cache_dir::rung_cache_dir;
use crate::rung_providers_for::rung_providers_for;
use crate::system_catalog::system_catalog;
use crate::{ComputeUnit, OnnxRuntimeError, RungProviders};

pub fn provider_lists(
    unit: ComputeUnit,
    cache_dir: Option<&Path>,
    vitisai_options: &BTreeMap<String, String>,
) -> Result<RungProviders, OnnxRuntimeError> {
    let cache_dir = rung_cache_dir(unit, cache_dir)?;
    let platform = build_platform();
    let described = describe_provider_lists(platform, unit, cache_dir, vitisai_options)?;
    let loaded = initialize(None)?;
    let catalog = if platform == ProviderPlatform::Windows { loaded.parent().and_then(system_catalog) } else { None };
    let lists = resolved_lists(described, |d| resolve_entry(d, platform, unit, catalog.as_deref(), &library_carries))?;
    Ok(rung_providers_for(unit, lists))
}
