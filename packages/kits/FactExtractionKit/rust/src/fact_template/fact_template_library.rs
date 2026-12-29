use std::collections::BTreeMap;

use super::{FactTemplateDefinition, FactTemplateFields, FactTemplateLibraryError, FactTemplateSelection};
use crate::FactExtractionError;

#[derive(Debug, Clone)]
pub struct FactTemplateLibrary {
    pub templates: BTreeMap<String, FactTemplateDefinition>,
    pub digest: String,
}
fn invalid(s: &str) -> FactExtractionError {
    FactExtractionError::InvalidRequest(s.into())
}
impl FactTemplateLibrary {
    pub const CATALOG_ID: &'static str = "arctic-template-selector-v1";
    /// The same library with every template's variants removed, for a selector
    /// that names templates only: each template renders with its base fields
    /// and yields no variant. Digest and bits are unchanged. Swift:
    /// `FactTemplateLibrary.withoutVariants()`.
    pub fn without_variants(&self) -> Self {
        let mut library = self.clone();
        for definition in library.templates.values_mut() {
            definition.variants.clear();
        }
        library
    }
    /// Highest assignable template bit. `kg_facts.template_bitmap` is an i64
    /// and bit 63 is its sign bit, so templates use 0..=62.
    pub const MAXIMUM_BIT: i64 = 62;
    /// The template library schema this product reads (contract 2.0.0:
    /// shapes, slots, `fixed`, `extras`, `slot_map`, projection over slots).
    pub const SCHEMA_VERSION: i64 = 2;
    /// The loaded template-to-bit table.
    pub fn template_bits(&self) -> BTreeMap<String, i64> {
        self.templates.iter().map(|(name, d)| (name.clone(), d.bit)).collect()
    }
    /// Refuses this library when it contradicts the bits an estate has already
    /// recorded: a recorded template must keep its bit, and a recorded bit may
    /// not pass to another template. A recorded template missing from this
    /// library is retired; its bit stays reserved. Checked in template-name
    /// order so the first refusal is deterministic. Mirrors Swift
    /// `validate(recordedBits:)`.
    pub fn validate_recorded_bits(&self, recorded: &BTreeMap<String, i64>) -> Result<(), FactTemplateLibraryError> {
        let mut holder: BTreeMap<i64, &String> = BTreeMap::new();
        for (name, bit) in recorded {
            // `recorded` iterates in name order, so the first (smallest) name
            // per bit is kept, as Swift's `min` does; a consistent record has
            // one name per bit anyway.
            holder.entry(*bit).or_insert(name);
        }
        for (template, bit) in self.template_bits() {
            if let Some(recorded_bit) = recorded.get(&template) {
                if *recorded_bit != bit {
                    return Err(FactTemplateLibraryError::ReassignedBit { template, recorded_bit: *recorded_bit, library_bit: bit });
                }
            }
            if let Some(owner) = holder.get(&bit) {
                if **owner != template {
                    return Err(FactTemplateLibraryError::BitHeldByAnotherTemplate {
                        bit, recorded_template: (*owner).clone(), library_template: template });
                }
            }
        }
        Ok(())
    }
    pub fn layout(
        &self,
        s: &FactTemplateSelection,
    ) -> Result<FactTemplateFields, FactExtractionError> {
        self.templates
            .get(&s.template)
            .and_then(|d| d.layout(s.variant.as_deref()))
            .ok_or_else(|| invalid("unknown template/variant"))
    }
}
