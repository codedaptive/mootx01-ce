//! A formal-concept attribute as its wire text.

use substrate_ml::formal_concept_analysis::FormalAttribute;

pub(super) fn formal_attribute_value(attribute: &FormalAttribute) -> String {
    format!(
        "{}.{}={}",
        attribute.namespace, attribute.key, attribute.value
    )
}
