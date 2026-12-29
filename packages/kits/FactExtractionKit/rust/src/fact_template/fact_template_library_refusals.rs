use std::collections::BTreeSet;

use super::{FactTemplateDefinition, FactTemplateLibrary, FactTemplateLibraryError};
use crate::FactShapeCatalog;

impl FactTemplateLibrary {
    /// Why `definition`'s shape is refused, `None` when it is valid. Checked in
    /// this order: `fields` is exactly the shape's slots in order, then
    /// `extras` in order; `required_fields` is exactly the shape's required
    /// fields; every `fixed` key (in key order) is a slot with a word that is
    /// not blank; every `slot_map` key (in key order) is a slot that is not
    /// fixed and has at least one source field. Swift:
    /// `FactTemplateLibrary.shapeRefusal`.
    pub(super) fn shape_refusal(definition: &FactTemplateDefinition) -> Option<FactTemplateLibraryError> {
        let template = definition.template.clone();
        let slots = definition.shape.slots();
        let expected: Vec<&str> =
            slots.iter().copied().chain(definition.extras.iter().map(String::as_str)).collect();
        if definition.fields.iter().map(String::as_str).ne(expected) {
            return Some(FactTemplateLibraryError::ShapeFields { template });
        }
        let required = definition.shape.required_fields();
        if definition.required_fields.len() != required.len()
            || definition.required_fields.iter().map(String::as_str).collect::<BTreeSet<_>>()
                != required.iter().copied().collect()
        {
            return Some(FactTemplateLibraryError::ShapeRequired { template });
        }
        if let Some((field, _)) = definition
            .fixed
            .iter()
            .find(|(field, word)| !slots.contains(&field.as_str()) || word.trim().is_empty())
        {
            return Some(FactTemplateLibraryError::FixedField { template, field: field.clone() });
        }
        if let Some((slot, _)) = definition.slot_map.iter().find(|(slot, sources)| {
            !slots.contains(&slot.as_str()) || definition.fixed.contains_key(*slot) || sources.is_empty()
        }) {
            return Some(FactTemplateLibraryError::SlotMap { template, slot: slot.clone() });
        }
        None
    }
    /// Why `definition`'s projection block is refused, `None` when it is
    /// valid. Checked in this order: the block is present; every subject,
    /// object and `when` field (in block order) is a base field; every
    /// predicate (in block order) is in `FactShapeCatalog`; the guarantee
    /// holds. The guarantee is what makes every valid fact storable: the last
    /// subject field is required, so some subject is always filled; and some
    /// alternative without `when` has a required object field, or the
    /// unconditional object fields cover a whole `required_any_of` group, so
    /// some object is always filled. The block is checked against the base
    /// field set, which is what `without_variants` renders. Swift:
    /// `FactTemplateLibrary.projectionRefusal`.
    pub(super) fn projection_refusal(definition: &FactTemplateDefinition) -> Option<FactTemplateLibraryError> {
        let template = definition.template.clone();
        let Some(rule) = &definition.projection else {
            return Some(FactTemplateLibraryError::ProjectionMissing { template });
        };
        let fields: BTreeSet<&String> = definition.fields.iter().collect();
        let named = rule.subject.iter().chain(rule.predicates.iter().flat_map(|a| {
            std::iter::once(&a.object).chain(a.when.as_ref().map(|w| &w.field))
        }));
        for field in named {
            if !fields.contains(field) {
                return Some(FactTemplateLibraryError::ProjectionField { template, field: field.clone() });
            }
        }
        if let Some(bad) = rule.predicates.iter().find(|a| FactShapeCatalog::shape_for_predicate(&a.predicate).is_none()) {
            return Some(FactTemplateLibraryError::ProjectionPredicate { template, predicate: bad.predicate.clone() });
        }
        let required: BTreeSet<&String> = definition.required_fields.iter().collect();
        let unconditional: BTreeSet<&String> =
            rule.predicates.iter().filter(|a| a.when.is_none()).map(|a| &a.object).collect();
        let subject_ok = rule.subject.last().is_some_and(|f| required.contains(f));
        let object_ok = unconditional.iter().any(|f| required.contains(f))
            || definition.required_any_of.iter().any(|g| !g.is_empty() && g.iter().all(|f| unconditional.contains(f)));
        if !(subject_ok && object_ok) {
            return Some(FactTemplateLibraryError::ProjectionGuarantee { template });
        }
        None
    }
}
