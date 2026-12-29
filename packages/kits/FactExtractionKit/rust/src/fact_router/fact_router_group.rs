use super::router_refusal::router_refusal;
use super::{is_router_id, FactRouterCurves};
use crate::fact_level_map::{level_map_refusal, FactLevelRule};
use crate::FactExtractionError;
use std::collections::{BTreeMap, BTreeSet};

/// One template group's router (one per finder). Swift: `FactRouterGroup`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactRouterGroup {
    /// The group's templates in name order; a template's index is its bit in
    /// the routed bitmaps and breaks ties in the send order.
    pub templates: Vec<String>,
    /// The group's variant ids, in the config's order.
    pub variants: Vec<String>,
    /// Template → the trusted variant; every other variant is an alternative.
    pub trusted: BTreeMap<String, String>,
    /// bins mode: variant → template → cut byte; a vote passes at byte >= cut.
    pub cut_bytes: BTreeMap<String, BTreeMap<String, u8>>,
    /// curves mode's parameters, or `None` when the config gives the group
    /// none (it can then route in bins mode only).
    pub curves: Option<FactRouterCurves>,
    /// bins mode: template → the level map's rule at the estate's quality
    /// level, which replaces the template's bins cut; a template without one
    /// keeps its cut. Empty as the config gives the group; `applying` sets it.
    /// Curves mode never reads it.
    pub level_rules: BTreeMap<String, FactLevelRule>,
}

impl FactRouterGroup {
    /// A group from its parts, validated as Swift's `FactRouterGroup.init`:
    /// templates strictly sorted, non-empty and at most 63; at least one
    /// variant (a group of one routes bin 2 only), all distinct; every template trusts a listed variant; a cut byte
    /// for every (variant, template); when `curves` is given, a 256-entry
    /// non-decreasing table for every (variant, template) and `k` and
    /// `k_floor` in 1..=65535; every template and variant an id
    /// (`is_router_id`).
    pub fn new(
        templates: Vec<String>,
        variants: Vec<String>,
        trusted: BTreeMap<String, String>,
        cut_bytes: BTreeMap<String, BTreeMap<String, u8>>,
        curves: Option<FactRouterCurves>,
    ) -> Result<Self, FactExtractionError> {
        let template_set: BTreeSet<&String> = templates.iter().collect();
        let variant_set: BTreeSet<&String> = variants.iter().collect();
        let valid = !templates.is_empty()
            && templates.len() <= 63
            && templates.iter().all(|t| is_router_id(t))
            && variants.iter().all(|v| is_router_id(v))
            && templates.windows(2).all(|w| w[0] < w[1])
            && !variants.is_empty()
            && variant_set.len() == variants.len()
            && trusted.keys().collect::<BTreeSet<_>>() == template_set
            && trusted.values().all(|v| variant_set.contains(v))
            && cut_bytes.keys().collect::<BTreeSet<_>>() == variant_set
            && cut_bytes.values().all(|by_t| by_t.keys().collect::<BTreeSet<_>>() == template_set)
            && curves.as_ref().is_none_or(|curves| {
                curves.tables.keys().collect::<BTreeSet<_>>() == variant_set
                    && curves.tables.values().all(|by_t| {
                        by_t.keys().collect::<BTreeSet<_>>() == template_set
                            && by_t.values().all(|table| table.len() == 256 && table.windows(2).all(|w| w[0] <= w[1]))
                    })
                    && (1..=65535).contains(&curves.k)
                    && (1..=65535).contains(&curves.k_floor)
            });
        if !valid {
            return Err(router_refusal());
        }
        Ok(Self { templates, variants, trusted, cut_bytes, curves, level_rules: BTreeMap::new() })
    }

    /// This group routing each template of `level_rules` by its rule in bins
    /// mode, with the rule's strong variant as the template's trusted variant
    /// (its best span and probability make the entry). Called on the group as
    /// the config gives it (`FactRouterConfig::groups`), which holds no rules.
    /// A template not the group's, or a rule naming a variant outside it, its
    /// strong variant as weak, `b_a > t_a`, or no weak variant with
    /// `b_a < t_a` (an empty `t_b` is "A alone" and has no backup band), is
    /// `level_map_refusal()`. Swift: `FactRouterGroup.applying(levelRules:)`.
    pub fn applying(&self, level_rules: BTreeMap<String, FactLevelRule>) -> Result<Self, FactExtractionError> {
        let mut trusted = self.trusted.clone();
        for (template, rule) in &level_rules {
            let valid = trusted.contains_key(template)
                && self.variants.contains(&rule.strong)
                && (!rule.t_b.is_empty() || rule.b_a == rule.t_a)
                && !rule.t_b.contains_key(&rule.strong)
                && rule.t_b.keys().all(|v| self.variants.contains(v))
                && rule.b_a <= rule.t_a;
            if !valid {
                return Err(level_map_refusal());
            }
            trusted.insert(template.clone(), rule.strong.clone());
        }
        Ok(Self { trusted, level_rules, ..self.clone() })
    }
}
