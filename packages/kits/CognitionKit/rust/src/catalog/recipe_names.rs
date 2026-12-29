use super::recipe_catalog;

/// The names of all shipped recipes, in catalog order.
pub fn recipe_names() -> Vec<String> {
    recipe_catalog().into_iter().map(|d| d.name).collect()
}
