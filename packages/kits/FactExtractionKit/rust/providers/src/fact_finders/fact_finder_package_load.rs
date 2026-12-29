// Over 150 lines: `FactFinderPackage::load` is one ordered chain of checks (first failure wins) and splitting it
// would be a logic change.
//! `FactFinderPackage::load`: reads and validates a finder package.
use super::gliclass_member_boundaries::check_gliclass_member_boundaries;
use super::raw_manifest::RawManifest;
use super::support::{level_map_refusal_text, sha256};
use super::{FactFinder, FactFinderPackage, FactFinderSeed, FactFinderVariant, FACT_FINDERS_ARCHITECTURE, FINDER_NAMES};
use crate::arctic_selector::{ArcticMemberManifest, MAXIMUM_SPAN_BUDGET};
use crate::gliclass_member::load_gliclass_finder_member;
use crate::gliclass_runtime::reserved_marker;
use crate::selector_package::verified_library;
use fact_extraction_kit::{
    is_router_id, json_has_duplicate_keys, json_is_well_formed, FactExtractionError, FactFinderMember, FactRouterConfig,
    FactRouterThresholdMode, FactTemplateShape,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The finder that holds templates of `shape`: its manifest name.
fn shape_name(shape: FactTemplateShape) -> &'static str {
    match shape {
        FactTemplateShape::Factoid => "factoid",
        FactTemplateShape::Fact => "fact",
    }
}

impl FactFinderPackage {
    pub fn load(directory: &Path, threshold_mode: Option<FactRouterThresholdMode>) -> Result<Self, String> {
        let manifest_refusal = || "invalid finder package manifest".to_string();
        let router_refusal = || "invalid finder router".to_string();
        let members_refusal = || "invalid finder members".to_string();
        let manifest_bytes = std::fs::read(directory.join("selector_manifest.json")).map_err(|_| manifest_refusal())?;
        // Text both ports' parsers read alike, before the decoder (`json_is_well_formed`): serde_json reads
        // nesting to 128, past the shared limit Swift holds.
        if !json_is_well_formed(&manifest_bytes) {
            return Err(manifest_refusal());
        }
        let manifest: RawManifest = serde_json::from_slice(&manifest_bytes).map_err(|_| manifest_refusal())?;
        // A repeated key would read as its last value here and its first in Swift.
        if json_has_duplicate_keys(&manifest_bytes) || manifest.schema_version != 3
            || !(1..=MAXIMUM_SPAN_BUDGET).contains(&manifest.span_budget)
            || manifest.architecture != FACT_FINDERS_ARCHITECTURE
            || manifest.diagnostic_only == Some(true)
            || !manifest.finders.keys().map(String::as_str).eq(FINDER_NAMES)
        {
            return Err(manifest_refusal());
        }
        let library = verified_library(
            directory,
            &manifest.template_files_sha256,
            &manifest.template_sha256,
            &manifest.template_identity_format,
        )?;
        let router_bytes = std::fs::read(directory.join("router_config.json")).map_err(|_| router_refusal())?;
        if sha256(&router_bytes) != manifest.router_config_sha256 {
            return Err(router_refusal());
        }
        // The parser's own message passes through, so the curves refusal names its key, as Swift's does.
        let router = FactRouterConfig::parse(&router_bytes, threshold_mode).map_err(|error| match error {
            FactExtractionError::InvalidRequest(reason) => reason,
            _ => router_refusal(),
        })?;
        if !router.groups.keys().map(String::as_str).eq(FINDER_NAMES) {
            return Err(router_refusal());
        }
        let level_map = Self::level_map(directory, manifest.level_map_sha256.as_deref(), &router).map_err(|_| level_map_refusal_text())?;
        let finder_loop = Self::finder_loop(directory, manifest.finder_loop_sha256.as_deref())?;
        let mut finders = Vec::new();
        let mut seen = BTreeSet::new();
        for name in FINDER_NAMES {
            let raw = &manifest.finders[name];
            let group = &router.groups[name];
            if raw.labels.is_empty()
                || !raw.labels.windows(2).all(|pair| pair[0] < pair[1])
                || !raw.label_texts.keys().eq(raw.labels.iter())
                || !raw.label_texts.values().all(|text| !text.is_empty() && reserved_marker(text).is_none())
            {
                return Err("invalid finder labels".into());
            }
            let shape_templates: BTreeSet<&String> = library
                .templates
                .values()
                .filter(|d| shape_name(d.shape) == name)
                .map(|d| &d.template)
                .collect();
            if raw.labels.iter().collect::<BTreeSet<_>>() != shape_templates {
                return Err("finder labels differ from templates".into());
            }
            if group.templates != raw.labels {
                return Err(router_refusal());
            }
            if raw.variants.keys().collect::<BTreeSet<_>>() != group.variants.iter().collect::<BTreeSet<_>>() {
                return Err(members_refusal());
            }
            // A seed directory is a router id (so one plain lowercase path component), used once in the
            // package, and, when it exists, the package's own child: a link, even to a sibling seed, is refused,
            // because it would load another member's files under this name.
            let root = std::fs::canonicalize(directory).ok();
            for subdirectory in raw.variants.values().flatten() {
                let escapes = match std::fs::canonicalize(directory.join(subdirectory)) {
                    Ok(resolved) => root.as_ref().map(|r| r.join(subdirectory)) != Some(resolved),
                    Err(_) => false,
                };
                if !is_router_id(subdirectory) || !seen.insert(subdirectory.clone()) || escapes {
                    return Err(members_refusal());
                }
            }
            if raw.variants.values().any(Vec::is_empty) {
                return Err(members_refusal());
            }
            let mut variants = Vec::new();
            for id in &group.variants {
                // `FactRouterConfig` admits only `gliclass` and `arctic` models.
                let kind = FactFinderMember::parse(&router.variant_models[id]).ok_or_else(router_refusal)?;
                let mut seeds = Vec::new();
                for subdirectory in &raw.variants[id] {
                    let path = directory.join(subdirectory);
                    let (gliclass, arctic) = match kind {
                        FactFinderMember::Gliclass => {
                            let member = load_gliclass_finder_member(&path)?;
                            if member.labels != raw.labels || member.max_labels != raw.labels.len() {
                                return Err("invalid GLiClass finder member".into());
                            }
                            check_gliclass_member_boundaries(&path, &raw.label_texts)?;
                            (Some(member), None)
                        }
                        FactFinderMember::Arctic => {
                            let member = ArcticMemberManifest::load(&path)?;
                            if member.labels().iter().collect::<BTreeSet<_>>() != raw.labels.iter().collect::<BTreeSet<_>>() {
                                return Err("invalid Arctic finder member".into());
                            }
                            if member.sequence_lengths().last().copied().unwrap_or(0) < manifest.span_budget + 2 {
                                return Err("invalid Arctic finder member".into());
                            }
                            (None, Some(member))
                        }
                    };
                    seeds.push(FactFinderSeed { name: subdirectory.clone(), directory: path, gliclass, arctic });
                }
                variants.push(FactFinderVariant { id: id.clone(), kind, seeds });
            }
            finders.push(FactFinder {
                name: name.into(),
                labels: raw.labels.clone(),
                label_texts: raw.label_texts.clone(),
                variants,
                router: group.clone(),
            });
        }
        let vocab = std::fs::read(directory.join("vocab.txt")).map_err(|_| manifest_refusal())?;
        let resolution = Self::resolution(level_map.as_ref(), &BTreeMap::new(), &router);
        let finders = Self::routed(finders, &resolution, &router)?;
        Ok(Self {
            directory: directory.into(),
            template_sha256: manifest.template_sha256,
            manifest_sha256: sha256(&manifest_bytes),
            vocab_sha256: sha256(&vocab),
            span_budget: manifest.span_budget,
            library,
            finders,
            router,
            level_map,
            finder_loop,
            quality_levels: resolution.clone(),
            default_quality_levels: resolution,
        })
    }
}
